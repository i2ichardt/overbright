//! Translations of the tools' own words (docs/modding/translations.md, docs/modding/asset-format/text.md §3.10).
//!
//! A mod pack may carry `text/<language>/words.toml` (`ob.words/1.0`): a `[words]` table from the English text of a
//! word to its text in the language. The language is the game's (`qol::setup::language_in_use`); the packs are read
//! weakest first and a stronger pack's entry wins. A word with no entry stays English, so a table can be partial; a
//! language with no file, or a file that is wrong, leaves everything English and the log says why. Nothing is
//! machine-translated and none ships.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const SCHEMA: &str = "ob.words/1.0";
pub const MAX_BYTES: u64 = 1 << 20;
/// One word's longest text.
pub const MAX_TEXT: usize = 400;

/// The file of `language` (a key `[a-z][a-z0-9_]{0,31}`) in a pack.
pub fn file_of(root: &Path, language: &str) -> PathBuf {
    root.join("text").join(language).join("words.toml")
}

/// One file's table.
pub fn parse(text: &str) -> Result<(HashMap<String, String>, Vec<(String, String)>), String> {
    let doc: toml::Table = text.parse().map_err(|e: toml::de::Error| format!("not valid TOML: {}", e.message()))?;
    match doc.get("schema").and_then(toml::Value::as_str) {
        Some(SCHEMA) => {}
        Some(o) => return Err(format!("schema {o} is not {SCHEMA}")),
        None => return Err(format!("schema = \"{SCHEMA}\" is missing")),
    }
    let mut out = HashMap::new();
    let mut bad = Vec::new();
    match doc.get("words") {
        None => {}
        Some(toml::Value::Table(t)) => {
            for (k, v) in t {
                match v.as_str() {
                    Some(s) if !s.is_empty() && s.len() <= MAX_TEXT && !s.contains('\0') => {
                        out.insert(k.clone(), s.to_string());
                    }
                    Some(_) => bad.push((k.clone(), format!("the text is empty, longer than {MAX_TEXT} bytes or has a NUL"))),
                    None => bad.push((k.clone(), "the text is not a string".into())),
                }
            }
        }
        Some(_) => return Err("words is not a table".into()),
    }
    Ok((out, bad))
}

/// The table of `language` from the packs `roots` (weakest first, `(pack id, folder)`). English has none of its own:
/// its words are the source text.
pub fn load(language: &str, roots: &[(String, PathBuf)]) -> HashMap<String, String> {
    let mut all = HashMap::new();
    if language.eq_ignore_ascii_case("english") {
        return all;
    }
    let valid = language.len() <= 32
        && language.starts_with(|c: char| c.is_ascii_lowercase())
        && language.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
    if !valid {
        log::warn!("words: {language:?} is not a language key; the words stay English");
        return all;
    }
    for (id, root) in roots {
        let path = file_of(root, language);
        let Ok(meta) = std::fs::metadata(&path) else { continue };
        if !meta.is_file() || meta.len() > MAX_BYTES {
            log::warn!("mod pack {id}: text/{language}/words.toml is not used: not a file or larger than {MAX_BYTES} bytes");
            continue;
        }
        match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|t| parse(&t)) {
            Ok((t, bad)) => {
                for (k, why) in bad {
                    log::warn!("mod pack {id}: text/{language}/words.toml: {k:?} is not used: {why}");
                }
                all.extend(t);
            }
            Err(why) => log::warn!("mod pack {id}: text/{language}/words.toml is not used: {why}; its words stay English"),
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_reads_and_names_what_it_skips() {
        let (t, bad) = parse("schema = \"ob.words/1.0\"\n[words]\n\"Back\" = \"Zurück\"\n\"Save\" = \"\"\n\"Open\" = 3\n").unwrap();
        assert_eq!(t.len(), 1);
        assert_eq!(t["Back"], "Zurück");
        assert_eq!(bad.len(), 2);
        assert!(parse("schema = \"x\"").is_err());
        assert!(parse("[words]").is_err());
    }

    #[test]
    fn the_stronger_pack_wins_and_a_bad_file_leaves_english() {
        let base = std::env::temp_dir().join(format!("words-{}", ob_core::unique_tag()));
        let pack = |name: &str, body: &str| {
            let root = base.join(name);
            std::fs::create_dir_all(root.join("text/german")).unwrap();
            std::fs::write(file_of(&root, "german"), body).unwrap();
            (name.to_string(), root)
        };
        let weak = pack("a", "schema = \"ob.words/1.0\"\n[words]\nBack = \"Zurueck\"\nOpen = \"Oeffnen\"\n");
        let strong = pack("b", "schema = \"ob.words/1.0\"\n[words]\nBack = \"Zurück\"\n");
        let broken = pack("c", "[[");
        let t = load("german", &[weak, strong, broken]);
        assert_eq!((t["Back"].as_str(), t["Open"].as_str()), ("Zurück", "Oeffnen"));
        assert!(load("english", &[]).is_empty());
        assert!(load("French/..", &[]).is_empty());
        assert!(load("french", &[("a".into(), base.join("a"))]).is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }
}
