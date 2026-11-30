//! Installing a downloaded release beside the running one, and the swap's states (docs/launcher.md "Updates").
//!
//! A portable install is a folder. An update never changes it: the new version is unpacked into a new sibling folder
//! (`overbright-<version>-<os>-x86_64`), the old folder stays, and two small files tie them together:
//!
//! * `update-pending.txt` in the NEW folder: a token, the old folder's name and version, and the new version's state
//!   (`fresh`: never started a game; `started`: the start marker went (the game's start was past); `rolledback`).
//! * `update-replaced-by.txt` in the OLD folder: the same token and the new folder's name.
//!
//! At each start the launcher reads its own folder ([`plan`]): the new version removes the old folder once it has
//! started a game ([`Plan::RemoveOld`]; on Windows a folder whose program still runs cannot be removed, so the next
//! start tries again); a new version whose first start did not finish offers the way back ([`Plan::OfferRollback`]); an
//! old version finds the new one rolled back and removes it ([`Plan::RemoveNew`]). The only folders this code ever
//! removes are the two it made the files for: a sibling of the running one, with the token's file inside, never a
//! symlink, never one that holds a folder Overbright was told to protect (saves, settings, mods, the asset cache,
//! player folders), and a portable install's `data` folder is kept even then.

use std::fs;
use std::path::{Component, Path, PathBuf};

use super::update_check::{Http, Release, SUMS_NAME, verify_file};

/// In the new folder.
pub const PENDING: &str = "update-pending.txt";
/// In the old folder.
pub const REPLACED: &str = "update-replaced-by.txt";
/// The program's name beside which the files live.
const PROGRAM: &str = if cfg!(windows) { "overbright.exe" } else { "overbright" };
/// A portable install's data folder is never removed with the old folder.
const KEEP: &str = ob_core::platform::dirs::PORTABLE_DATA;
/// More than this many bytes unpacked: the archive is refused.
const UNPACKED_LIMIT: u64 = 16 << 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Fresh,
    Started,
    RolledBack,
}

impl State {
    fn word(self) -> &'static str {
        match self {
            State::Fresh => "fresh",
            State::Started => "started",
            State::RolledBack => "rolledback",
        }
    }
}

/// The file in the new folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pending {
    pub token: String,
    /// The old folder's name (a sibling).
    pub old: String,
    pub old_version: String,
    pub state: State,
}

impl Pending {
    pub fn text(&self) -> String {
        format!(
            "# Overbright's update: the version in the folder {} is replaced by this one once this one has started.\n\
             # Written and removed by the launcher; do not edit.\ntoken {}\nold {}\nold_version {}\nstate {}\n",
            self.old,
            self.token,
            self.old,
            self.old_version,
            self.state.word()
        )
    }

    pub fn parse(t: &str) -> Option<Pending> {
        let get = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(' ')).map(|v| v.trim().to_string());
        let state = match get("state")?.as_str() {
            "fresh" => State::Fresh,
            "started" => State::Started,
            "rolledback" => State::RolledBack,
            _ => return None,
        };
        Some(Pending { token: get("token")?, old: get("old")?, old_version: get("old_version").unwrap_or_default(), state })
    }
}

/// The file in the old folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replaced {
    pub token: String,
    /// The new folder's name (a sibling).
    pub new: String,
    pub new_version: String,
}

impl Replaced {
    pub fn text(&self) -> String {
        format!(
            "# Overbright's update: this folder is replaced by the folder {} (version {}). The new version removes this \
             folder after its first successful start.\n# Written and removed by the launcher; do not edit.\ntoken {}\nnew {}\nnew_version {}\n",
            self.new, self.new_version, self.token, self.new, self.new_version
        )
    }

    pub fn parse(t: &str) -> Option<Replaced> {
        let get = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(' ')).map(|v| v.trim().to_string());
        Some(Replaced { token: get("token")?, new: get("new")?, new_version: get("new_version").unwrap_or_default() })
    }
}

fn read_pending(dir: &Path) -> Option<Pending> {
    Pending::parse(&fs::read_to_string(dir.join(PENDING)).ok()?)
}

fn read_replaced(dir: &Path) -> Option<Replaced> {
    Replaced::parse(&fs::read_to_string(dir.join(REPLACED)).ok()?)
}

/// A name that is one plain path component (a sibling folder's name).
fn plain_name(n: &str) -> bool {
    !n.is_empty() && matches!(Path::new(n).components().collect::<Vec<_>>().as_slice(), [Component::Normal(_)])
}

/// A fresh token (only to tie the two files together; not a secret).
fn new_token() -> String {
    use sha2::{Digest, Sha256};
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let h = Sha256::digest(format!("{t} {} {:p}", std::process::id(), &t).as_bytes());
    h[..12].iter().map(|b| format!("{b:02x}")).collect()
}

/// What the launcher has to do about a swap at its start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    Nothing,
    /// This (new) version has started a game: remove the old folder.
    RemoveOld { old: PathBuf },
    /// This (new) version's first start did not finish: offer the old one.
    OfferRollback { old: PathBuf, old_version: String },
    /// This (old) version's replacement was rolled back: remove the new folder.
    RemoveNew { new: PathBuf },
    /// This (old) folder's replacement is gone: forget the file.
    Forget,
}

/// What to do about a swap, from the files in `own` (the running program's folder) and whether the last start of the
/// game did not finish. Reads only.
pub fn plan(own: &Path, start_unfinished: bool) -> Plan {
    let Some(parent) = own.parent() else { return Plan::Nothing };
    if let Some(p) = read_pending(own) {
        if !plain_name(&p.old) {
            return Plan::Nothing;
        }
        let old = parent.join(&p.old);
        return match p.state {
            // (An old folder that is already gone: the note is only removed.)
            State::Started => Plan::RemoveOld { old },
            State::Fresh if start_unfinished && old.join(PROGRAM).is_file() => {
                Plan::OfferRollback { old, old_version: p.old_version }
            }
            _ => Plan::Nothing,
        };
    }
    if let Some(r) = read_replaced(own) {
        if !plain_name(&r.new) {
            return Plan::Nothing;
        }
        let new = parent.join(&r.new);
        if !new.is_dir() {
            return Plan::Forget;
        }
        if read_pending(&new).is_some_and(|p| p.token == r.token && p.state == State::RolledBack) {
            return Plan::RemoveNew { new };
        }
    }
    Plan::Nothing
}

/// The new version has started a game: its folder's state goes from `fresh` to `started` (the next start removes the
/// old folder). Cheap and silent: a folder with no swap is left alone.
pub fn note_started(own: &Path) {
    if let Some(mut p) = read_pending(own).filter(|p| p.state == State::Fresh) {
        p.state = State::Started;
        let _ = fs::write(own.join(PENDING), p.text());
    }
}

/// Marks the new folder `own` as rolled back and returns the old version's program to start. The old version then
/// removes this folder at its start ([`Plan::RemoveNew`]).
pub fn roll_back(own: &Path) -> Result<PathBuf, String> {
    let mut p = read_pending(own).ok_or("there is no update to go back from")?;
    let parent = own.parent().ok_or("no parent folder")?;
    if !plain_name(&p.old) {
        return Err("the old folder's name is not usable".into());
    }
    let exe = parent.join(&p.old).join(PROGRAM);
    if !exe.is_file() {
        return Err(format!("The old version is gone ({}).", exe.display()));
    }
    p.state = State::RolledBack;
    fs::write(own.join(PENDING), p.text()).map_err(|e| e.to_string())?;
    Ok(exe)
}

/// Removes `target`, a folder this module made the token files for. `other` is the running program's folder (the
/// other half of the swap), `is_new` says which half `target` is, `protect` are folders that must stay.
fn remove_checked(target: &Path, other: &Path, is_new: bool, protect: &[PathBuf]) -> Result<(), String> {
    let meta = fs::symlink_metadata(target).map_err(|e| format!("{}: {e}", target.display()))?;
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return Err(format!("{} is not a plain folder", target.display()));
    }
    if target == other || target.parent().is_none() || target.parent() != other.parent() {
        return Err(format!("{} is not a sibling of the running install", target.display()));
    }
    let file = if is_new {
        // target is the new folder; `other` is the old one and names it.
        let r = read_replaced(other).ok_or("no update note in the old folder")?;
        let p = read_pending(target).ok_or("no update note in the new folder")?;
        if p.token != r.token || Some(r.new.as_str()) != target.file_name().and_then(|n| n.to_str()) {
            return Err("the update notes do not match".into());
        }
        PENDING
    } else {
        let p = read_pending(other).ok_or("no update note in the new folder")?;
        let r = read_replaced(target).ok_or("no update note in the old folder")?;
        if p.token != r.token || p.old != target.file_name().and_then(|n| n.to_str()).unwrap_or("") {
            return Err("the update notes do not match".into());
        }
        REPLACED
    };
    let canon = fs::canonicalize(target).map_err(|e| e.to_string())?;
    for p in protect {
        let p = fs::canonicalize(p).unwrap_or_else(|_| p.clone());
        if p.starts_with(&canon) && !(p.starts_with(canon.join(KEEP)) || p == canon) {
            return Err(format!("{} holds {}, which stays", target.display(), p.display()));
        }
        if p == canon {
            return Err(format!("{} is protected", target.display()));
        }
    }
    let mut left = false;
    for e in fs::read_dir(target).map_err(|e| e.to_string())? {
        let e = e.map_err(|e| e.to_string())?;
        let name = e.file_name();
        if name == file {
            continue;
        }
        if name == KEEP {
            left = true;
            continue;
        }
        let path = e.path();
        let t = e.file_type().map_err(|e| e.to_string())?;
        let r = if t.is_dir() { fs::remove_dir_all(&path) } else { fs::remove_file(&path) };
        r.map_err(|e| format!("{}: {e}", path.display()))?;
    }
    // The note goes last: a removal that failed halfway (a program still running on Windows) is found again.
    fs::remove_file(target.join(file)).map_err(|e| e.to_string())?;
    if !left {
        fs::remove_dir(target).map_err(|e| format!("{}: {e}", target.display()))?;
    }
    Ok(())
}

/// Carries out [`Plan::RemoveOld`] from the new folder `own`. On an error (Windows: the old program still runs) the
/// notes stay and the next start tries again.
pub fn finish_remove_old(own: &Path, protect: &[PathBuf]) -> Result<(), String> {
    let p = read_pending(own).ok_or("no update note")?;
    if !plain_name(&p.old) {
        return Err("the old folder's name is not usable".into());
    }
    let old = own.parent().ok_or("no parent folder")?.join(&p.old);
    if old.exists() {
        remove_checked(&old, own, false, protect)?;
    }
    fs::remove_file(own.join(PENDING)).map_err(|e| e.to_string())
}

/// Carries out [`Plan::RemoveNew`] from the old folder `own`.
pub fn finish_remove_new(own: &Path, protect: &[PathBuf]) -> Result<(), String> {
    let r = read_replaced(own).ok_or("no update note")?;
    if !plain_name(&r.new) {
        return Err("the new folder's name is not usable".into());
    }
    let new = own.parent().ok_or("no parent folder")?.join(&r.new);
    if new.exists() {
        remove_checked(&new, own, true, protect)?;
    }
    fs::remove_file(own.join(REPLACED)).map_err(|e| e.to_string())
}

/// Carries out [`Plan::Forget`].
pub fn forget(own: &Path) {
    let _ = fs::remove_file(own.join(REPLACED));
}

/// A relative archive path that stays inside the folder it is unpacked into.
fn safe_rel(name: &str) -> Option<PathBuf> {
    let p = Path::new(name.trim_end_matches('/'));
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::Normal(n) if !n.to_string_lossy().contains(['\\', ':']) => out.push(n),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!out.as_os_str().is_empty()).then_some(out)
}

/// Unpacks a release archive (`.tar.gz` or `.zip`) into `dest`; only files and folders, nothing outside `dest`.
pub fn unpack(archive: &Path, dest: &Path) -> Result<(), String> {
    fs::create_dir_all(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let name = archive.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let bad = |e: &dyn std::fmt::Display| format!("The archive could not be unpacked ({e}). Nothing was installed.");
    let mut total = 0u64;
    if name.ends_with(".zip") {
        let z = ob_formats::formats::zip::Zip::open(archive).map_err(|e| bad(&format!("{e:#}")))?;
        for e in &z.entries {
            let rel = safe_rel(&e.name).ok_or_else(|| bad(&format!("{} leaves the folder", e.name)))?;
            total += e.size as u64;
            if total > UNPACKED_LIMIT {
                return Err(bad(&"too large"));
            }
            let to = dest.join(rel);
            if let Some(d) = to.parent() {
                fs::create_dir_all(d).map_err(|e| bad(&e))?;
            }
            fs::write(&to, z.read(e).map_err(|e| bad(&format!("{e:#}")))?).map_err(|e| bad(&e))?;
        }
        return Ok(());
    }
    let f = fs::File::open(archive).map_err(|e| bad(&e))?;
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(f));
    tar.set_preserve_permissions(true);
    tar.set_unpack_xattrs(false);
    for e in tar.entries().map_err(|e| bad(&e))? {
        let mut e = e.map_err(|e| bad(&e))?;
        let ty = e.header().entry_type();
        if !(ty.is_file() || ty.is_dir()) {
            continue_if_pax(ty).map_err(|()| bad(&"it holds a link or a special file"))?;
            continue;
        }
        let path = e.path().map_err(|e| bad(&e))?.to_string_lossy().into_owned();
        safe_rel(&path).ok_or_else(|| bad(&format!("{path} leaves the folder")))?;
        total += e.size();
        if total > UNPACKED_LIMIT {
            return Err(bad(&"too large"));
        }
        if !e.unpack_in(dest).map_err(|e| bad(&e))? {
            return Err(bad(&format!("{path} leaves the folder")));
        }
    }
    Ok(())
}

/// Entries that are neither file nor folder: the PAX headers the tar crate handles itself are fine, links are not.
fn continue_if_pax(ty: tar::EntryType) -> Result<(), ()> {
    if ty.is_pax_global_extensions() || ty.is_pax_local_extensions() || ty.is_gnu_longname() || ty.is_gnu_longlink() {
        Ok(())
    } else {
        Err(())
    }
}

/// Copies a folder's files (no links), for a portable install's data.
fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let t = e.file_type()?;
        let dest = to.join(e.file_name());
        if t.is_dir() {
            copy_tree(&e.path(), &dest)?;
        } else if t.is_file() {
            fs::copy(e.path(), dest)?;
        }
    }
    Ok(())
}

/// What staging made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Staged {
    pub dir: PathBuf,
    pub version: String,
}

/// Downloads the release's archive for this system and its `SHA256SUMS`, refuses a mismatch, unpacks into a new
/// sibling folder of `own` and ties the two with the notes. Nothing of the running install changes but the one note
/// in it. A portable install's marker and `data` folder are copied into the new folder (the old ones stay).
pub fn stage(http: &dyn Http, rel: &Release, own: &Path) -> Result<Staged, String> {
    let parent = own.parent().ok_or("The program's folder has no parent folder.")?;
    let archive = rel.archive().ok_or("This release has no archive for this system.")?;
    let sums = rel.asset(SUMS_NAME).ok_or("This release has no checksum list. Nothing was installed.")?;
    let old = own.file_name().and_then(|n| n.to_str()).filter(|n| plain_name(n)).ok_or("The program's folder name is not usable.")?;
    let version = rel.version.to_string();
    let work = parent.join(format!(".overbright-update-{version}"));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir(&work).map_err(|e| format!("{}: {e} (is the folder writable?)", work.display()))?;
    let r = stage_in(http, rel, own, parent, old, &version, &work, archive, sums);
    let _ = fs::remove_dir_all(&work);
    r
}

#[allow(clippy::too_many_arguments)]
fn stage_in(
    http: &dyn Http,
    rel: &Release,
    own: &Path,
    parent: &Path,
    old: &str,
    version: &str,
    work: &Path,
    archive: &super::update_check::Asset,
    sums: &super::update_check::Asset,
) -> Result<Staged, String> {
    let _ = rel;
    let text = http.get(&sums.url, super::update_check::LIST_LIMIT)?;
    let text = String::from_utf8_lossy(&text).into_owned();
    let file = work.join(&archive.name);
    http.download(&archive.url, &file, super::update_check::ARCHIVE_LIMIT)?;
    verify_file(&file, &text, &archive.name)?;
    let out = work.join("unpacked");
    unpack(&file, &out)?;
    let _ = fs::remove_file(&file);
    let tops: Vec<_> = fs::read_dir(&out).map_err(|e| e.to_string())?.flatten().collect();
    let [top] = tops.as_slice() else { return Err("The archive does not hold one folder. Nothing was installed.".into()) };
    let top_name = top.file_name().to_string_lossy().into_owned();
    if !top.path().join(PROGRAM).is_file() || !plain_name(&top_name) {
        return Err("The archive does not hold Overbright. Nothing was installed.".into());
    }
    let mut dir = parent.join(&top_name);
    let mut n = 2;
    while dir.exists() {
        dir = parent.join(format!("{top_name}-{n}"));
        n += 1;
    }
    let src = top.path();
    if ob_core::platform::dirs::is_portable(own) {
        for name in [ob_core::platform::dirs::PORTABLE_FILE, ob_core::platform::dirs::PORTABLE_FOLDER, KEEP] {
            let from = own.join(name);
            if from.is_dir() {
                copy_tree(&from, &src.join(name)).map_err(|e| format!("{}: {e}", from.display()))?;
            } else if from.is_file() {
                fs::copy(&from, src.join(name)).map_err(|e| format!("{}: {e}", from.display()))?;
            }
        }
    }
    let token = new_token();
    let new_name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    let pending = Pending { token: token.clone(), old: old.to_string(), old_version: env!("CARGO_PKG_VERSION").into(), state: State::Fresh };
    fs::write(src.join(PENDING), pending.text()).map_err(|e| e.to_string())?;
    let replaced = Replaced { token, new: new_name, new_version: version.to_string() };
    fs::write(own.join(REPLACED), replaced.text()).map_err(|e| format!("{}: {e}", own.display()))?;
    if let Err(e) = fs::rename(&src, &dir) {
        let _ = fs::remove_file(own.join(REPLACED));
        return Err(format!("{}: {e}", dir.display()));
    }
    Ok(Staged { dir, version: version.to_string() })
}

/// The program to start in a staged folder.
pub fn program_in(dir: &Path) -> PathBuf {
    dir.join(PROGRAM)
}
