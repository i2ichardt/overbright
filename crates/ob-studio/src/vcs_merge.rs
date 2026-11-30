//! The per-field git merge of a mod's files (docs/modding/studio-cli.md, "Version control"): the merge driver
//! `overbright-studio-cli vcs merge-driver %O %A %B %P` that `vcs init` sets up for the mod's documents.
//!
//! A document is a list of keyed items ([`crate::history::doc`]): a map's prop edits and races, a record overlay's
//! values, the texture list's textures. Two branches that changed different items merge cleanly; so do two that
//! changed different fields of one item (a prop's position on one side, its rotation on the other). An item or
//! field both changed differently is a **conflict entry**: the merged file keeps this side's value (so it always
//! reads), and the entry (both values and the base) goes to the mod's `.editor/conflicts.json`, where the window's
//! Conflicts view and `vcs conflicts` list it. Resolving one (ours, theirs or an edited value) is a step of the mod's
//! history. The file never holds a text conflict marker.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::history::doc::{self, WHOLE};

/// The conflict entries of a mod, in its editor folder.
pub const FILE: &str = "conflicts.json";
/// The name of the driver in `.gitattributes` and git's configuration.
pub const DRIVER: &str = "overbright-studio";

/// One value both sides changed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conflict {
    /// The document (`map.obmap`, `records/car.toml`).
    pub doc: String,
    /// The item's key (`prop:add/a1`); `file` when the document is one item.
    pub item: String,
    /// The field inside the item, or "" when the whole item conflicts.
    pub field: String,
    /// The value in the common ancestor, in ours, in theirs (JSON text; None: not there).
    pub base: Option<String>,
    pub ours: Option<String>,
    pub theirs: Option<String>,
}

impl Conflict {
    /// A name for lists and history steps.
    pub fn name(&self) -> String {
        if self.field.is_empty() { format!("{}#{}", self.doc, self.item) } else { format!("{}#{}.{}", self.doc, self.item, self.field) }
    }

    fn same(&self, o: &Conflict) -> bool {
        (&self.doc, &self.item, &self.field) == (&o.doc, &o.item, &o.field)
    }
}

/// A merged document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Merged {
    pub text: String,
    pub conflicts: Vec<Conflict>,
}

fn pick3(
    base: Option<&String>,
    ours: Option<&String>,
    theirs: Option<&String>,
) -> Result<Option<String>, ()> {
    if ours == theirs || base == theirs {
        Ok(ours.cloned())
    } else if base == ours {
        Ok(theirs.cloned())
    } else {
        Err(())
    }
}

fn object(v: Option<&String>) -> Option<Map<String, Value>> {
    match v {
        None => Some(Map::new()),
        Some(t) => serde_json::from_str::<Value>(t).ok()?.as_object().cloned(),
    }
}

/// An item all three sides have as JSON objects, merged field by field; the fields both changed.
fn merge_fields(
    docname: &str,
    key: &str,
    b: Option<&String>,
    o: Option<&String>,
    t: Option<&String>,
    conflicts: &mut Vec<Conflict>,
) -> Option<String> {
    let (bo, oo, to) = (object(b)?, object(o)?, object(t)?);
    let mut out = Map::new();
    let mut names: Vec<&String> = oo.keys().collect();
    names.extend(to.keys().filter(|k| !oo.contains_key(*k)));
    names.extend(bo.keys().filter(|k| !oo.contains_key(*k) && !to.contains_key(*k)));
    for k in names {
        let s = |m: &Map<String, Value>| m.get(k).map(Value::to_string);
        let (bv, ov, tv) = (s(&bo), s(&oo), s(&to));
        let v = match pick3(bv.as_ref(), ov.as_ref(), tv.as_ref()) {
            Ok(v) => v,
            Err(()) => {
                conflicts.push(Conflict {
                    doc: docname.into(),
                    item: key.into(),
                    field: k.clone(),
                    base: bv,
                    ours: ov.clone(),
                    theirs: tv,
                });
                ov
            }
        };
        if let Some(v) = v {
            out.insert(k.clone(), serde_json::from_str(&v).ok()?);
        }
    }
    Some(Value::Object(out).to_string())
}

fn whole(docname: &str, base: Option<&str>, ours: &str, theirs: &str) -> Merged {
    Merged {
        text: ours.to_string(),
        conflicts: vec![Conflict {
            doc: docname.into(),
            item: WHOLE.into(),
            field: String::new(),
            base: base.map(str::to_string),
            ours: Some(ours.to_string()),
            theirs: Some(theirs.to_string()),
        }],
    }
}

/// Merge document `docname`: `base` is the common ancestor (None: both sides added the file).
pub fn merge_texts(docname: &str, base: Option<&str>, ours: &str, theirs: &str) -> Merged {
    let clean = |text: &str| Merged { text: text.to_string(), conflicts: vec![] };
    if ours == theirs || base == Some(theirs) {
        return clean(ours);
    }
    if base == Some(ours) {
        return clean(theirs);
    }
    let bi = base.map_or(Some(Vec::new()), |b| doc::items(docname, b));
    let (Some(bi), Some(oi), Some(ti)) = (bi, doc::items(docname, ours), doc::items(docname, theirs)) else {
        return whole(docname, base, ours, theirs);
    };
    if oi.iter().any(|(k, _)| k == WHOLE) || ti.iter().any(|(k, _)| k == WHOLE) {
        return whole(docname, base, ours, theirs);
    }
    let map = |v: &[(String, String)]| -> std::collections::BTreeMap<String, String> { v.iter().cloned().collect() };
    let (bm, om, tm) = (map(&bi), map(&oi), map(&ti));
    let mut conflicts = Vec::new();
    let mut items = Vec::new();
    let keys: Vec<&String> = oi.iter().map(|(k, _)| k).chain(ti.iter().map(|(k, _)| k).filter(|k| !om.contains_key(*k))).collect();
    for k in keys {
        let (b, o, t) = (bm.get(k), om.get(k), tm.get(k));
        let v = match pick3(b, o, t) {
            Ok(v) => v,
            Err(()) => {
                let before = conflicts.len();
                match merge_fields(docname, k, b, o, t, &mut conflicts) {
                    Some(v) => Some(v),
                    None => {
                        conflicts.truncate(before);
                        conflicts.push(Conflict {
                            doc: docname.into(),
                            item: k.clone(),
                            field: String::new(),
                            base: b.cloned(),
                            ours: o.cloned(),
                            theirs: t.cloned(),
                        });
                        o.cloned()
                    }
                }
            }
        };
        if let Some(v) = v {
            items.push((k.clone(), v));
        }
    }
    match doc::join(docname, &items) {
        Some(text) if doc::check(docname, &text).is_ok() => Merged { text, conflicts },
        _ => whole(docname, base, ours, theirs),
    }
}

/// `text` with the conflict's value set to `value` (None: removed): the item, or the field inside it.
pub fn apply(docname: &str, text: &str, c: &Conflict, value: Option<&str>) -> Result<String, String> {
    let mut items = doc::items(docname, text).ok_or_else(|| format!("{docname} does not read"))?;
    if c.item == WHOLE {
        return value.map(str::to_string).ok_or_else(|| format!("{docname} cannot be removed here"));
    }
    let at = items.iter().position(|(k, _)| *k == c.item);
    if c.field.is_empty() {
        match (at, value) {
            (Some(i), Some(v)) => items[i].1 = v.to_string(),
            (Some(i), None) => {
                items.remove(i);
            }
            (None, Some(v)) => items.push((c.item.clone(), v.to_string())),
            (None, None) => {}
        }
    } else {
        let i = at.ok_or_else(|| format!("{} is not in {docname} any more", c.item))?;
        let mut o = object(Some(&items[i].1)).ok_or_else(|| format!("{} is not a set of fields", c.item))?;
        match value {
            Some(v) => {
                o.insert(c.field.clone(), serde_json::from_str(v).map_err(|e| format!("the value is not JSON: {e}"))?);
            }
            None => {
                o.remove(&c.field);
            }
        }
        items[i].1 = Value::Object(o).to_string();
    }
    let out = doc::join(docname, &items).ok_or_else(|| format!("that value does not read back in {docname}"))?;
    doc::check(docname, &out)?;
    Ok(out)
}

// ---- the entries on the disk ---------------------------------------------------------------------------------------

#[derive(Default, Serialize, Deserialize)]
struct Store {
    #[serde(default)]
    conflicts: Vec<Conflict>,
}

/// The conflict entries waiting in the mod whose editor folder is `edir`.
pub fn read(edir: &Path) -> Vec<Conflict> {
    std::fs::read_to_string(edir.join(FILE)).ok().and_then(|t| serde_json::from_str::<Store>(&t).ok()).unwrap_or_default().conflicts
}

fn write(edir: &Path, list: Vec<Conflict>) -> Result<(), String> {
    let path = edir.join(FILE);
    if list.is_empty() {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", path.display())),
            _ => Ok(()),
        };
    }
    std::fs::create_dir_all(edir).map_err(|e| format!("{}: {e}", edir.display()))?;
    let text = serde_json::to_string_pretty(&Store { conflicts: list }).map_err(|e| e.to_string())? + "\n";
    ob_core::platform::fs::write_atomic(&path, text.as_bytes(), false).map_err(|e| e.to_string())
}

/// Add entries (one that is there for the same value is replaced).
pub fn add(edir: &Path, new: &[Conflict]) -> Result<(), String> {
    let mut list = read(edir);
    list.retain(|o| !new.iter().any(|n| n.same(o)));
    list.extend(new.iter().cloned());
    write(edir, list)
}

/// Take one entry away (it was decided).
pub fn forget(edir: &Path, c: &Conflict) -> Result<(), String> {
    let mut list = read(edir);
    list.retain(|o| !o.same(c));
    write(edir, list)
}

// ---- the driver ------------------------------------------------------------------------------------------------

/// The mod folder a repository path belongs to: the nearest folder above the file that holds `map.obmap`.
pub fn mod_of(file: &Path) -> Option<PathBuf> {
    file.ancestors().skip(1).find(|d| d.join(ob_map::tools::map::store::FILE).is_file()).map(Path::to_path_buf)
}

/// What the driver did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Driven {
    pub doc: String,
    pub conflicts: Vec<Conflict>,
}

/// The merge driver's work: `base`, `ours` and `theirs` are the temporary files git gives, `rel` the file's path in
/// the repository and `cwd` where git runs the driver (the repository's top). The merged text goes to `ours`.
pub fn drive(base: &Path, ours: &Path, theirs: &Path, rel: &str, cwd: &Path) -> Result<Driven, String> {
    let read_text = |p: &Path| std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
    let (o, t) = (read_text(ours)?, read_text(theirs)?);
    let b = read_text(base).ok().filter(|b| !b.is_empty());
    let file = cwd.join(rel);
    let mod_dir = mod_of(&file);
    let docname = match &mod_dir {
        Some(m) => file.strip_prefix(m).map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_else(|_| rel.to_string()),
        None => file.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
    };
    let merged = merge_texts(&docname, b.as_deref(), &o, &t);
    if merged.text != o {
        ob_core::platform::fs::write_atomic(ours, merged.text.as_bytes(), false).map_err(|e| format!("{}: {e}", ours.display()))?;
    }
    if !merged.conflicts.is_empty() {
        let edir = mod_dir.unwrap_or_else(|| file.parent().map(Path::to_path_buf).unwrap_or_default()).join(ob_map::tools::map::store::EDITOR_DIR);
        add(&edir, &merged.conflicts)?;
    }
    Ok(Driven { doc: docname, conflicts: merged.conflicts })
}

/// The documents the driver is set for in `.gitattributes`.
pub fn attributed_docs() -> Vec<String> {
    let mut v: Vec<String> = crate::MOD_DOCS.iter().map(|s| s.to_string()).collect();
    v.sort();
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use ob_map::tools::map::format::MapMod;

    fn map(text: &str) -> String {
        MapMod::parse(text).unwrap().write()
    }

    const BASE: &str = "overbright-map 1\nname = Docks\n\n[prop.add]\nid = a1\nregion = L4RA\nsolid = XO_CONE_01\nposition = 1 2 3\nrotation = 1 0 0 0 1 0 0 0 1\n";

    #[test]
    fn different_fields_of_one_prop_merge_and_the_same_field_is_a_conflict_entry() {
        let moved = BASE.replace("position = 1 2 3", "position = 9 2 3");
        let turned = BASE.replace("rotation = 1 0 0 0 1 0 0 0 1", "rotation = 0 1 0 -1 0 0 0 0 1");
        let m = merge_texts("map.obmap", Some(&map(BASE)), &map(&moved), &map(&turned));
        assert!(m.conflicts.is_empty(), "{:?}", m.conflicts);
        assert!(m.text.contains("position = 9 2 3") && m.text.contains("rotation = 0 1 0 -1 0 0 0 0 1"), "{}", m.text);

        let other = BASE.replace("position = 1 2 3", "position = 5 5 5");
        let m = merge_texts("map.obmap", Some(&map(BASE)), &map(&moved), &map(&other));
        assert_eq!(m.conflicts.len(), 1);
        assert_eq!((m.conflicts[0].item.as_str(), m.conflicts[0].field.as_str()), ("prop:add/a1", "position"));
        assert!(m.text.contains("position = 9 2 3"), "ours stays in the file");
        assert!(!m.text.contains("<<<<") && MapMod::parse(&m.text).is_ok());
    }

    #[test]
    fn a_chosen_value_is_set_into_the_item() {
        let moved = BASE.replace("position = 1 2 3", "position = 9 2 3");
        let other = BASE.replace("position = 1 2 3", "position = 5 5 5");
        let m = merge_texts("map.obmap", Some(&map(BASE)), &map(&moved), &map(&other));
        let c = &m.conflicts[0];
        let text = apply("map.obmap", &m.text, c, c.theirs.as_deref()).unwrap();
        assert!(text.contains("position = 5 5 5"), "{text}");
    }
}
