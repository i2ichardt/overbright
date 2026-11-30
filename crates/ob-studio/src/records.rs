//! The game's own records as Data rows (docs/modding/asset-format/records.md): the car type records (car, handling
//! and engine values), the performance packages (the shop's parts) and the preset rides (the cars races start
//! from), one row per record and one column per field of [`ob_asset_format::records::catalog`]. A mod's values are
//! an overlay file per kind in its folder (`records/<kind>.toml`, a document of the mod's history, so every edit is
//! an undo step); the rows say for each value whether it is the original's, yours or another mod's, exactly as the
//! map kinds do ([`crate::changes`]).
//!
//! * [`rows`]: the Changes-view rows of a kind, from the original records and the overlay files.
//! * [`plan`]: cells as typed (paste, fill, CSV, one edit) into the overlay: all of them checked, or every refusal.
//! * [`items`] / [`join`] / [`check`]: an overlay file as the history's items (one per record and field).

use ob_asset_format::records::{self as rec, Entry, File, Stack};

use crate::changes::{From, Row, Value};
use crate::data::{CellEdit, Refusal};

/// The car type records' kind (`records/car.toml`).
pub const CAR: &str = rec::CAR;
/// The performance packages' kind (`records/part.toml`).
pub const PART: &str = rec::PART;
/// The preset rides' kind (`records/preset.toml`).
pub const PRESET: &str = rec::PRESET;
/// Every record kind, in the Data page's order.
pub const KINDS: [&str; 3] = [CAR, PART, PRESET];
/// The overlay files in a mod's folder (documents of its history), in [`KINDS`] order.
pub const FILES: [&str; 3] = ["records/car.toml", "records/part.toml", "records/preset.toml"];

/// The overlay file of `kind`.
pub fn file_of(kind: &str) -> &'static str {
    KINDS.iter().position(|k| *k == kind).map_or(FILES[0], |i| FILES[i])
}

/// The kind whose overlay file `doc` is.
pub fn kind_of_file(doc: &str) -> Option<&'static str> {
    FILES.iter().position(|f| *f == doc).map(|i| KINDS[i])
}

/// The record kind `kind` names, as a `'static` name.
pub fn kind(kind: &str) -> Option<&'static str> {
    KINDS.iter().copied().find(|k| *k == kind)
}

/// The history item of the mod's opt-in to values beyond the game's own range (`File::beyond_limits`).
pub const BEYOND_ITEM: &str = "@beyond_limits";

/// The row key of a record (`car:350Z`, `part:engine-2`).
pub fn key_of(kind: &str, name: &str) -> String {
    format!("{kind}:{name}")
}

fn name_in_key<'a>(kind: &str, key: &'a str) -> &'a str {
    key.strip_prefix(kind).and_then(|k| k.strip_prefix(':')).unwrap_or(key)
}

/// The records of `kind` in the game folder `root`, as the files store them (no overlay).
pub fn originals(root: &std::path::Path, kind: &str) -> Result<Vec<Vec<u8>>, String> {
    let read = |rel: &str| {
        let path = ob_core::game_fs::path(root, rel);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    use ob_formats::formats::bundle;
    match kind {
        CAR => ob_assets::car::car_type_records_original(&read("GLOBAL/GLOBALB.BUN")?)
            .map(|v| v.into_iter().map(|(_, r)| r).collect())
            .map_err(|e| format!("{e:#}")),
        PRESET => {
            let g = read("GLOBAL/GLOBALB.BUN")?;
            let c = bundle::chunks(&g, 0).find(|c| c.id == 0x30220).ok_or("no preset rides in GLOBALB")?;
            Ok(c.body.chunks_exact(rec::PRESET_SIZE).map(<[u8]>::to_vec).collect())
        }
        PART => {
            let raw = ob_formats::formats::jdlz::decompress(&read("GLOBAL/GlobalB.lzc")?).map_err(|e| format!("{e:#}"))?;
            let career = bundle::chunks(&raw, 0).find(|c| c.id == 0x8003_4A10).ok_or("no career data in GlobalB.lzc")?;
            let p = career.child(0x34A15).ok_or("no performance packages in the career data")?;
            Ok(p.body.chunks_exact(rec::PART_SIZE).map(<[u8]>::to_vec).collect())
        }
        other => Err(format!("`{other}` is not a record kind")),
    }
}

/// A value as a Changes-view value.
fn value(f: &rec::Field, v: f64) -> toml::Value {
    rec::toml_of(f, v)
}

/// The rows of `mine`'s kind: for every record and field the original's value, this mod's (`mine`) and the winner
/// of the packs above this one (`above`, strongest last).
pub fn rows(originals: &[Vec<u8>], mine: &File, above: &Stack) -> Vec<Row> {
    let Some(kind) = kind(&mine.kind) else { return Vec::new() };
    originals
        .iter()
        .map(|r| {
            let name = rec::record_name(kind, r);
            let values = rec::catalog(kind)
                .iter()
                .map(|f| {
                    let original = rec::read(f, r);
                    let yours = mine.get(&name, &f.key).map(|e| e.value);
                    let top = above.winner(&name, &f.key);
                    let (from, game) = match (top, yours) {
                        (Some((p, v)), _) => (From::Other(p.to_string()), v),
                        (None, Some(v)) => (From::Yours, v),
                        (None, None) => (From::Original, original),
                    };
                    Value {
                        field: f.key.clone(),
                        from,
                        game: Some(value(f, game)),
                        yours: yours.map(|v| value(f, v)),
                        original: Some(value(f, original)),
                    }
                })
                .collect();
            Row { kind, key: key_of(kind, &name), added: false, values }
        })
        .collect()
}

/// The rows with the overlay as the mod's file has it (an unreadable file counts as none) and no other mod above.
pub fn rows_from_text(kind: &str, originals: &[Vec<u8>], text: &str) -> Vec<Row> {
    let mine = read(kind, text).unwrap_or_else(|_| File::new(kind));
    rows(originals, &mine, &Stack::new())
}

/// `edits` (cells as typed) applied to `file`, every cell checked against its field's range: the new file, or every
/// refusal. A value equal to the original's removes the entry (the overlay then says nothing about it).
pub fn plan(file: &File, originals: &[Vec<u8>], edits: &[CellEdit]) -> Result<File, Vec<Refusal>> {
    let kind = file.kind.as_str();
    let mut out = file.clone();
    let mut bad = Vec::new();
    for e in edits {
        let name = name_in_key(kind, &e.key);
        let label = rec::field(kind, e.field).map_or(e.field.to_string(), |f| f.label.clone());
        let refuse = |why: String| Refusal { row: e.key.clone(), column: label.clone(), why };
        let Some(r) = originals.iter().find(|r| rec::record_name(kind, r) == name) else {
            bad.push(refuse("this install has no such record".into()));
            continue;
        };
        let Some(f) = rec::field(kind, e.field) else {
            bad.push(refuse(format!("is not a field of the {kind} records")));
            continue;
        };
        match rec::parse_text(f, &e.text) {
            Ok(v) => {
                if let Err(r) = out.set(name, e.field, v, Some(rec::read(f, r))) {
                    bad.push(refuse(r.message));
                }
            }
            Err(why) => bad.push(refuse(why)),
        }
    }
    if bad.is_empty() { Ok(out) } else { Err(bad) }
}

/// The history step's name for `edits`.
pub fn label(kind: &str, edits: &[CellEdit]) -> String {
    match edits {
        [e] => format!("{} {} {}", name_in_key(kind, &e.key), e.field, e.text),
        more => format!("{} {kind} values", more.len()),
    }
}

/// The overlay file read from its text (an empty or absent file is an empty overlay).
pub fn read(kind: &str, text: &str) -> Result<File, String> {
    if text.trim().is_empty() {
        return Ok(File::new(kind));
    }
    rec::parse(kind, text.as_bytes()).map_err(|e| e.to_string())
}

/// The file as the history writes it.
pub fn write(file: &File) -> String {
    if file.entries.is_empty() && !file.beyond_limits { String::new() } else { rec::render(file) }
}

/// The history's items of an overlay file: one per record and field (`car:350Z@mass`), so two writers who changed
/// different fields both keep their change.
pub fn items(kind: &str, text: &str) -> Option<Vec<(String, String)>> {
    let f = read(kind, text).ok()?;
    let mut list: Vec<(String, String)> = f
        .entries
        .iter()
        .map(|e| (format!("{kind}:{}@{}", e.record, e.field), serde_json::json!([e.value, e.guard]).to_string()))
        .collect();
    if f.beyond_limits {
        list.push((format!("{kind}:{BEYOND_ITEM}"), "true".into()));
    }
    Some(list)
}

/// The file made of `items` (as [`items`] gives them).
pub fn join(kind: &str, items: &[(String, String)]) -> Option<String> {
    let mut f = File::new(kind);
    for (k, v) in items {
        if k.strip_prefix(kind).and_then(|k| k.strip_prefix(':')) == Some(BEYOND_ITEM) {
            f.beyond_limits = v == "true";
            continue;
        }
        let (record, field) = k.strip_prefix(kind)?.strip_prefix(':')?.split_once('@')?;
        let (value, guard): (f64, Option<f64>) = serde_json::from_str(v).ok()?;
        f.entries.push(Entry { record: record.into(), field: field.into(), value, guard });
    }
    Some(write(&f))
}

/// Whether `text` reads as the overlay file.
pub fn check(kind: &str, text: &str) -> Result<(), String> {
    read(kind, text).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(name: &str, mass: f32) -> Vec<u8> {
        let mut r = vec![0u8; rec::CAR_SIZE];
        r[..name.len()].copy_from_slice(name.as_bytes());
        rec::write(rec::field(rec::CAR, "mass").unwrap(), &mut r, f64::from(mass));
        r
    }

    fn edit(key: &str, field: &'static str, text: &str) -> CellEdit {
        CellEdit { key: key.into(), field, text: text.into() }
    }

    #[test]
    fn rows_say_where_each_value_comes_from() {
        let orig = vec![record("AAA", 1.25), record("BBB", 1.5)];
        let mut mine = File::new(rec::CAR);
        mine.set("AAA", "mass", 1.4, Some(1.25)).unwrap();
        let mut above = Stack::new();
        let mut other = File::new(rec::CAR);
        other.set("BBB", "mass", 2.0, None).unwrap();
        above.push("strong", other);
        let r = rows(&orig, &mine, &above);
        let mass = |i: usize| r[i].values.iter().find(|v| v.field == "mass").unwrap().clone();
        assert_eq!((r[0].key.as_str(), mass(0).from, mass(0).game), ("car:AAA", From::Yours, Some(toml::Value::Float(1.4))));
        assert_eq!((mass(1).from, mass(1).yours), (From::Other("strong".into()), None));
        assert_eq!(mass(0).original, Some(toml::Value::Float(1.25)));
    }

    #[test]
    fn edits_are_all_or_none_and_checked() {
        let orig = vec![record("AAA", 1.25)];
        let f = File::new(rec::CAR);
        let ok = plan(&f, &orig, &[edit("car:AAA", "mass", "1.3"), edit("car:AAA", "suv", "yes")]).unwrap();
        assert_eq!(ok.entries.len(), 2);
        assert_eq!(label(CAR, &[edit("car:AAA", "mass", "1.3")]), "AAA mass 1.3");
        let bad = plan(&f, &orig, &[edit("car:AAA", "mass", "1.3"), edit("car:AAA", "brake.balance", "1.5"), edit("car:ZZZ", "mass", "1")]).unwrap_err();
        assert_eq!(bad.len(), 2);
        assert!(bad[0].why.contains("outside"), "{}", bad[0].why);
        // The original's value again leaves no entry.
        let back = plan(&ok, &orig, &[edit("car:AAA", "mass", "1.25")]).unwrap();
        assert!(back.get("AAA", "mass").is_none() && back.get("AAA", "suv").is_some());
    }

    #[test]
    fn the_history_items_round_trip() {
        let mut f = File::new(rec::CAR);
        f.set("AAA", "mass", 1.4, Some(1.25)).unwrap();
        f.set("AAA", "rim.size", 18.0, None).unwrap();
        let text = write(&f);
        let list = items(CAR, &text).unwrap();
        assert_eq!(list.iter().map(|i| i.0.as_str()).collect::<Vec<_>>(), ["car:AAA@mass", "car:AAA@rim.size"]);
        assert_eq!(join(CAR, &list).unwrap(), text);
        assert_eq!(items(CAR, "").unwrap(), vec![]);
        assert!(check(CAR, "not toml [").is_err());
        assert_eq!((kind_of_file("records/part.toml"), file_of(PRESET)), (Some(PART), "records/preset.toml"));
    }

    #[test]
    fn a_package_and_a_preset_are_rows_by_their_own_names() {
        let mut p = vec![0u8; rec::PART_SIZE];
        p[0] = 3;
        p[4] = 2;
        let mut q = vec![0u8; rec::PRESET_SIZE];
        q[0x28..0x2B].copy_from_slice(b"RAC");
        let mut f = File::new(PART);
        f.set("engine-2", "part.0.price", 9000.0, Some(0.0)).unwrap();
        let r = rows(&[p], &f, &Stack::new());
        assert_eq!(r[0].key, "part:engine-2");
        let price = r[0].values.iter().find(|v| v.field == "part.0.price").unwrap();
        assert_eq!((price.from.clone(), price.yours.clone()), (From::Yours, Some(toml::Value::Integer(9000))));
        let r = rows(&[q.clone()], &File::new(PRESET), &Stack::new());
        assert_eq!(r[0].key, "preset:RAC");
        let edited = plan(&File::new(PRESET), &[q], &[edit("preset:RAC", "perf_level", "2")]).unwrap();
        assert_eq!(edited.get("RAC", "perf_level").map(|e| e.value), Some(2.0));
    }
}
