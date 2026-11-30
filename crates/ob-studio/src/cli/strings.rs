//! The game's strings on the command line (docs/modding/studio-cli.md "Strings"): the Data grid's `strings` kind
//! (`data show`, `data set`) and the translators' tables (`strings export`, `strings import`), the languages
//! (`strings languages`, `strings addlanguage`). Every write is one step of the mod's history, in the mod's file
//! `text/<language>/strings.toml`, with a request, a diff and a dry run like any edit.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ob_asset_format::strings::{self as fmt, Table};
use serde_json::{Value, json};

use super::{AUTHOR, BUSY, Done, Env, FAILED, Mod, NO_GAME, OK, USAGE, args, diff, fail};
use crate::data::{self, CellEdit, Grid};
use crate::history::{History, Outcome, disk};
use crate::strings as st;

/// Whether `data set` / `data import` / `data export` name the strings kind.
pub(super) fn is_strings(line: &args::Line) -> bool {
    line.args.get("kind").and_then(Value::as_str) == Some(st::KIND)
}

fn game(line: &args::Line, env: &Env) -> Result<PathBuf, Done> {
    line.flag("game").filter(|g| !g.is_empty()).map(PathBuf::from).or_else(|| env.game.clone()).ok_or_else(|| {
        fail(
            NO_GAME,
            "the game folder is not known: give --game <folder>, set NFSU2_ROOT, or choose it once in the launcher",
        )
    })
}

fn bad_language(language: &str, known: &[String]) -> Done {
    let mut d = fail(USAGE, format!("--language: no language `{language}`: use {}", known.join(", ")));
    d.doc["error"]["reason"] = json!("bad_language");
    d
}

/// The language `--language` names (any case), else the one the game is set to: the name as the game's file or the
/// pack that adds it spells it, and its key.
fn language(line: &args::Line, root: &Path, dir: &Path) -> Result<(String, String), Done> {
    let mut known = ob_assets::qol::setup::installed_languages(root);
    if known.is_empty() {
        known.push(ob_assets::game_assets::DEFAULT_LANGUAGE.to_string());
    }
    // A language this mod adds counts, enabled or not.
    if let Ok(rd) = std::fs::read_dir(dir.join("text")) {
        for e in rd.flatten() {
            let k = e.file_name().to_string_lossy().into_owned();
            let file = dir.join("text").join(&k).join("language.toml");
            if std::fs::read_to_string(&file)
                .ok()
                .is_some_and(|t| fmt::parse_language(&t).is_ok_and(|l| l.role == "player"))
                && !known.iter().any(|g| g.eq_ignore_ascii_case(&k))
            {
                known.push(k);
            }
        }
    }
    let asked = line.args.get("language").and_then(Value::as_str).filter(|l| !l.trim().is_empty());
    let name = match asked {
        Some(a) => {
            known.iter().find(|k| k.eq_ignore_ascii_case(a.trim())).cloned().ok_or_else(|| bad_language(a, &known))?
        }
        None => ob_assets::qol::setup::language_in_use(root),
    };
    let key = ob_assets::mod_packs::strings::key_of(&name);
    Ok((name, key))
}

struct Inputs {
    name: String,
    key: String,
    file: String,
    mine: Table,
    originals: Vec<st::Original>,
}

fn inputs(line: &args::Line, env: &Env, m: &Mod, h: &History) -> Result<Inputs, Done> {
    let root = game(line, env)?;
    let (name, key) = language(line, &root, &m.dir)?;
    let originals =
        (env.texts)(&root, &name).map_err(|e| fail(NO_GAME, format!("the game's {name} strings do not load: {e}")))?;
    let file = st::file_of(&key);
    let mine =
        st::read(h.doc(&file).unwrap_or_default()).map_err(|e| fail(FAILED, format!("{file} does not read: {e}")))?;
    Ok(Inputs { name, key, file, mine, originals })
}

/// The packs above this mod in the player's game, for the Data grid's "another mod".
fn above(m: &Mod, key: &str) -> Vec<(String, Table)> {
    ob_assets::mod_packs::ensure_mounted();
    let layers = ob_assets::mod_packs::strings::layers(key);
    layers.iter().position(|l| l.0 == m.folder).map_or(Vec::new(), |i| layers[i + 1..].to_vec())
}

/// The strings grid of the mod (`data show`, `data kinds`).
pub(super) fn grid(line: &args::Line, env: &Env, m: &Mod, h: &History) -> Result<Grid, Done> {
    let i = inputs(line, env, m, h)?;
    let rows = st::rows(&i.originals, &i.mine, &above(m, &i.key));
    Grid::from_rows(st::KIND, &rows).ok_or_else(|| fail(FAILED, "no strings rows"))
}

/// `data set --kind strings`: the text of one string, as one step.
pub(super) fn set(line: &args::Line, env: &Env, m: &Mod) -> Done {
    let t = |k: &str| line.args.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    if t("field") != "text" {
        let mut d = fail(
            USAGE,
            format!(
                "--field: `{}` cannot be changed here: only `text` can (see `data show --kind strings`)",
                t("field")
            ),
        );
        d.doc["error"]["reason"] = json!("bad_column");
        return d;
    }
    let edits = vec![CellEdit { key: t("row"), field: "text", text: t("value") }];
    commit(line, env, m, |_| Ok(edits), None)
}

/// Runs a change of the mod's strings file: `edits` from the inputs, one step named by `label` (or by the edits).
fn commit(
    line: &args::Line,
    env: &Env,
    m: &Mod,
    edits: impl FnOnce(&Inputs) -> Result<Vec<CellEdit>, Done>,
    label: Option<&dyn Fn(&Inputs, usize) -> String>,
) -> Done {
    match try_commit(line, env, m, edits, label) {
        Ok(d) | Err(d) => d,
    }
}

fn bad_value(e: String) -> Done {
    let mut d = fail(FAILED, e.clone());
    d.doc["error"]["reason"] = json!("bad_value");
    d.doc["error"]["detail"] = json!(e);
    d
}

fn open(m: &Mod, dry: bool) -> Result<History, Done> {
    let docs = crate::mod_docs(&m.dir);
    if dry {
        History::open_read(&m.dir, &m.edir, &docs, Arc::new(disk::Real))
    } else {
        History::open(&m.dir, &m.edir, &docs, AUTHOR, Arc::new(disk::Real))
    }
    .map_err(|e| fail(FAILED, format!("{}: {e}", m.dir.display())))
}

fn try_commit(
    line: &args::Line,
    env: &Env,
    m: &Mod,
    edits: impl FnOnce(&Inputs) -> Result<Vec<CellEdit>, Done>,
    label: Option<&dyn Fn(&Inputs, usize) -> String>,
) -> Result<Done, Done> {
    let dry = line.switch("dry-run");
    let mut h = open(m, dry)?;
    let i = inputs(line, env, m, &h)?;
    let edits = edits(&i)?;
    let after_table = st::plan(&i.mine, &i.originals, &edits).map_err(|r| bad_value(data::refusals_sentence(&r)))?;
    let label = label.map_or_else(|| st::label(&i.name, &edits), |f| f(&i, edits.len()));
    let before = h.doc(&i.file).unwrap_or_default().to_string();
    let after = st::write(&after_table);
    finish(&mut h, &i.file, before, after, label, dry)
}

/// Writes `after` as the mod's document `file`: a dry run shows the diff, a write is one step, saved.
fn finish(h: &mut History, file: &str, before: String, after: String, label: String, dry: bool) -> Result<Done, Done> {
    let mut doc = json!({ "label": label });
    if after == before {
        doc["outcome"] = json!("unchanged");
        return Ok(Done { code: OK, doc, text: vec![format!("Nothing to change: {label}")] });
    }
    let items = diff::items(file, &before, &after);
    doc["diff"] = json!({ "items": items, "lines": diff::lines(&before, &after, 2) });
    let mut text: Vec<String> = items
        .iter()
        .map(|i| format!("  {} {}", i["change"].as_str().unwrap_or(""), i["item"].as_str().unwrap_or("")))
        .collect();
    if dry {
        doc["outcome"] = json!("dry_run");
        text.insert(0, format!("Dry run, nothing written. {label} would change {} item(s):", items.len()));
        return Ok(Done { code: OK, doc, text });
    }
    if !h.writable() {
        let holder = match h.read_only_by() {
            Some(Some(o)) => format!("{} (process {})", o.program, o.pid),
            _ => "another program".to_string(),
        };
        let mut d = fail(BUSY, format!("{holder} has the mod open; nothing was changed"));
        d.doc["held_by"] = json!(holder);
        return Err(d);
    }
    let docs = BTreeMap::from([(file.to_string(), Some(after))]);
    let seq = match h.transact(AUTHOR, &label, None, &docs, None) {
        Ok(Outcome::Made(seq)) => seq,
        Ok(Outcome::Unchanged) => h.seq(),
        Ok(Outcome::Refused(why)) => return Err(fail(FAILED, format!("refused: {why}"))),
        Ok(o) => return Err(fail(FAILED, format!("not made: {o:?}"))),
        Err(e) => return Err(fail(FAILED, e.to_string())),
    };
    h.save().map_err(|e| fail(FAILED, format!("not saved: {e}")))?;
    doc["outcome"] = json!("made");
    doc["via"] = json!("file");
    doc["step"] = json!(seq);
    text.insert(0, format!("Made step {seq}: {label}"));
    Ok(Done { code: OK, doc, text })
}

/// `strings languages`: the languages the game can start in, and where each one's strings come from.
pub(super) fn languages(line: &args::Line, env: &Env, m: &Mod) -> Done {
    let root = match game(line, env) {
        Ok(r) => r,
        Err(d) => return d,
    };
    let game_files = ob_assets::qol::setup::game_languages(&root);
    let in_use = ob_assets::qol::setup::language_in_use(&root);
    let mut list = Vec::new();
    let mut names = ob_assets::qol::setup::installed_languages(&root);
    if names.is_empty() {
        names.push(ob_assets::game_assets::DEFAULT_LANGUAGE.to_string());
    }
    if let Ok(rd) = std::fs::read_dir(m.dir.join("text")) {
        for e in rd.flatten() {
            let k = e.file_name().to_string_lossy().into_owned();
            if fmt::valid_language_key(&k) && !names.iter().any(|n| n.eq_ignore_ascii_case(&k)) {
                names.push(k);
            }
        }
    }
    for n in &names {
        let key = ob_assets::mod_packs::strings::key_of(n);
        let table = std::fs::read_to_string(m.dir.join(st::file_of(&key))).ok().and_then(|t| st::read(&t).ok());
        let from_game =
            game_files.iter().any(|g| g.eq_ignore_ascii_case(n)) || n == ob_assets::game_assets::DEFAULT_LANGUAGE;
        let source = if from_game { "the game's file" } else { "added by a mod (English strings under it)" };
        list.push(json!({
            "language": n, "key": key, "source": source, "game_file": from_game,
            "in_use": n.eq_ignore_ascii_case(&in_use),
            "supported": ob_assets::game_assets::language_support(n) == ob_assets::game_assets::Support::Yes || !from_game,
            "mod_strings": table.map_or(0, |t| t.entries.len()),
        }));
    }
    let text = list
        .iter()
        .map(|l| {
            format!(
                "{}{}  {}  {} string(s) in this mod",
                l["language"].as_str().unwrap_or(""),
                if l["in_use"] == true { " (the game's)" } else { "" },
                l["source"].as_str().unwrap_or(""),
                l["mod_strings"]
            )
        })
        .collect();
    Done { code: OK, text, doc: json!({ "languages": list }) }
}

/// `strings addlanguage`: a language the mod adds, as one step (its manifest and an empty strings file).
pub(super) fn add_language(line: &args::Line, env: &Env, m: &Mod) -> Done {
    let name = line.args.get("name").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    let key = name.to_ascii_lowercase();
    if !fmt::valid_language_key(&key)
        || name.len() > 32
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return fail(USAGE, "--name: a language name is letters, digits and _, starting with a letter (Klingon)");
    }
    if let Some(root) = env.game.as_ref().or(line.flag("game").map(PathBuf::from).as_ref())
        && ob_assets::qol::setup::game_languages(root).iter().any(|g| g.eq_ignore_ascii_case(&name))
    {
        return fail(
            USAGE,
            format!("--name: the game already has {name}; change its strings with `data set --kind strings`"),
        );
    }
    let manifest = format!("text/{key}/language.toml");
    if m.dir.join(&manifest).is_file() {
        return fail(FAILED, format!("{manifest} exists already; the mod has this language"));
    }
    let dry = line.switch("dry-run");
    if !dry && std::fs::create_dir_all(m.dir.join("text").join(&key)).is_err() {
        return fail(FAILED, format!("cannot make text/{key}"));
    }
    let mut h = match open(m, dry) {
        Ok(h) => h,
        Err(d) => return d,
    };
    let label = format!("Add language {name}");
    match finish(&mut h, &manifest, String::new(), fmt::render_language(&name), label, dry) {
        Ok(d) | Err(d) => d,
    }
}

/// `strings export`: the language's strings as a translator's table (CSV, or PO for a `.po` file), never into the
/// game's folder: every string with the original's text beside the mod's, or with `--changed` only the mod's.
pub(super) fn export(line: &args::Line, env: &Env, m: &Mod) -> Done {
    let Some(to) = line.args.get("to").and_then(Value::as_str).filter(|t| !t.is_empty()) else {
        return fail(USAGE, "--to is needed: the CSV or PO file to write");
    };
    let h = match open(m, true) {
        Ok(h) => h,
        Err(d) => return d,
    };
    let i = match inputs(line, env, m, &h) {
        Ok(i) => i,
        Err(d) => return d,
    };
    let changed = line.args.get("changed").and_then(Value::as_bool).unwrap_or(false);
    let lines = st::lines(&i.originals, &i.mine, changed);
    let text = st::export(&lines, &i.key, st::is_po(to));
    if let Some(root) = game(line, env).ok().filter(|r| Path::new(to).starts_with(r)) {
        return fail(FAILED, format!("{to} is inside the game's folder {}; choose another place", root.display()));
    }
    if let Err(e) = ob_core::platform::fs::write_atomic(Path::new(to), text.as_bytes(), false) {
        return fail(FAILED, format!("{to}: {e}"));
    }
    Done {
        code: OK,
        text: vec![format!("{to} written: {} {} strings", lines.len(), i.name)],
        doc: json!({ "language": i.name, "file": to, "count": lines.len(), "format": if st::is_po(to) { "po" } else { "csv" } }),
    }
}

/// `strings import`: the texts of a translator's table, as one step. A line with no text is untranslated and left
/// out (`--keep-empty` keeps it as a blank string); a fuzzy PO entry is left out. One refused line refuses the file.
pub(super) fn import(line: &args::Line, env: &Env, m: &Mod) -> Done {
    let Some(from) = line.args.get("from").and_then(Value::as_str).filter(|t| !t.is_empty()) else {
        return fail(USAGE, "--from is needed: the CSV or PO file to read");
    };
    let text = match std::fs::read(from) {
        Ok(b) if b.len() as u64 <= 4 * fmt::MAX_BYTES => String::from_utf8_lossy(&b).into_owned(),
        Ok(_) => return fail(FAILED, format!("{from} is larger than {} bytes", 4 * fmt::MAX_BYTES)),
        Err(e) => return fail(FAILED, format!("{from}: {e}")),
    };
    let keep = line.args.get("keep-empty").and_then(Value::as_bool).unwrap_or(false);
    let got = match st::import(&text, st::is_po(from), keep) {
        Ok(g) => g,
        Err(e) => return bad_value(format!("{from}: {e}")),
    };
    let (fuzzy, untranslated) = (got.fuzzy, got.untranslated);
    let label = move |i: &Inputs, n: usize| format!("Import {n} {} strings", i.name);
    let mut d = commit(line, env, m, |i| Ok(st::edits_of(&got, &i.mine, &i.originals)), Some(&label));
    if d.code == OK {
        d.doc["untranslated"] = json!(untranslated);
        d.doc["fuzzy"] = json!(fuzzy);
        if untranslated + fuzzy > 0 {
            d.text.push(format!("  left out: {untranslated} untranslated, {fuzzy} fuzzy"));
        }
    }
    d
}
