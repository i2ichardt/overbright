use super::*;
use ob_formats::formats::hash::bin_hash;
use std::path::PathBuf;

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ob-strings-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn table(rows: &[(&str, &str)]) -> String {
    let mut s = String::from("schema = \"ob.strings/1.0\"\n");
    for (l, t) in rows {
        s += &format!("[[string]]\nlabel = \"{l}\"\ntext = \"{t}\"\n");
    }
    s
}

fn base(rows: &[(&str, &str)]) -> Strings {
    Strings { map: rows.iter().map(|(l, t)| (bin_hash(l), t.to_string())).collect() }
}

#[test]
fn no_pack_changes_nothing() {
    let _l = super::super::test_lock();
    mount(&[]);
    let mut s = base(&[("A", "a"), ("B", "b")]);
    let before = s.map.clone();
    apply(&mut s, "German", true);
    apply(&mut s, "English", true);
    assert_eq!(s.map, before);
    assert!(added_languages(&["English".into()]).is_empty());
}

#[test]
fn the_stronger_pack_wins_and_the_rest_stays_original() {
    let _l = super::super::test_lock();
    let (weak, strong) = (scratch("weak"), scratch("strong"));
    put(&weak, "text/german/strings.toml", &table(&[("A", "weak A"), ("B", "weak B")]));
    put(&strong, "text/german/strings.toml", &table(&[("A", "strong A")]));
    mount(&[("weak".into(), weak), ("strong".into(), strong)]);
    let mut s = base(&[("A", "a"), ("B", "b"), ("C", "c")]);
    apply(&mut s, "German", true);
    assert_eq!(s.get(bin_hash("A")), Some("strong A"));
    assert_eq!(s.get(bin_hash("B")), Some("weak B"));
    assert_eq!(s.get(bin_hash("C")), Some("c"));
    // Another language is untouched by German's file.
    let mut f = base(&[("A", "a")]);
    apply(&mut f, "French", true);
    assert_eq!(f.get(bin_hash("A")), Some("a"));
    mount(&[]);
}

#[test]
fn a_bad_file_or_entry_falls_back_to_the_original() {
    let _l = super::super::test_lock();
    let (a, b) = (scratch("bad-a"), scratch("bad-b"));
    put(&a, "text/german/strings.toml", "[[string]\nnot toml");
    put(
        &b,
        "text/german/strings.toml",
        "schema = \"ob.strings/1.0\"\n[[string]]\nlabel = \"A\"\ntext = \"ok\"\n[[string]]\nhash = \"0x1\"\nlabel = \"A\"\ntext = \"mismatch\"\n",
    );
    mount(&[("a".into(), a), ("b".into(), b)]);
    let mut s = base(&[("A", "a"), ("B", "b")]);
    apply(&mut s, "German", true);
    assert_eq!((s.get(bin_hash("A")), s.get(bin_hash("B"))), (Some("ok"), Some("b")));
    assert!(!s.map.contains_key(&1));
    mount(&[]);
}

#[test]
fn english_strings_a_pack_adds_reach_a_language_that_lacks_them() {
    let _l = super::super::test_lock();
    let p = scratch("fallback");
    put(&p, "text/english/strings.toml", &table(&[("NEW_ONE", "new"), ("A", "english A")]));
    put(&p, "text/german/strings.toml", &table(&[("A", "deutsch A")]));
    mount(&[("p".into(), p)]);
    let mut de = base(&[("A", "a"), ("B", "b")]);
    apply(&mut de, "German", true);
    assert_eq!(de.get(bin_hash("NEW_ONE")), Some("new"), "step 2 of the lookup");
    assert_eq!(de.get(bin_hash("A")), Some("deutsch A"));
    let mut fr = base(&[("A", "a")]);
    apply(&mut fr, "French", true);
    assert_eq!(fr.get(bin_hash("A")), Some("a"), "an English override does not reach a language that has the key");
    mount(&[]);
}

#[test]
fn a_pack_adds_a_language_over_the_english_table() {
    let _l = super::super::test_lock();
    let p = scratch("lang");
    put(&p, "text/klingon/language.toml", &ob_asset_format::strings::render_language("Klingon"));
    put(&p, "text/klingon/strings.toml", &table(&[("A", "nuq")]));
    put(&p, "text/Bad_Key/language.toml", &ob_asset_format::strings::render_language("X"));
    put(&p, "text/german/language.toml", &ob_asset_format::strings::render_language("German"));
    mount(&[("p".into(), p)]);
    let game = vec!["English".to_string(), "German".to_string()];
    let added = added_languages(&game);
    assert_eq!(added.len(), 1, "{added:?}");
    assert_eq!((added[0].key.as_str(), list_name(&added[0]).as_str()), ("klingon", "Klingon"));
    let mut s = base(&[("A", "a"), ("B", "b")]);
    apply(&mut s, "Klingon", false);
    assert_eq!((s.get(bin_hash("A")), s.get(bin_hash("B"))), (Some("nuq"), Some("b")));
    mount(&[]);
}

/// On the player's own game files: the string a pack replaces reads as the pack's, every other string is the
/// original's byte for byte, and a language the pack adds shows English under its own strings (needs NFSU2_ROOT).
#[test]
#[cfg_attr(not(ob_game), ignore = "needs NFSU2_ROOT (the player's own game files)")]
fn the_game_loads_the_packs_strings_over_the_originals() {
    use crate::frontend::assets::Assets;
    let _l = super::super::test_lock();
    let root = crate::testkit::game_root();
    mount(&[]);
    let plain = Assets::load_for(&root, "English").expect("English");
    let a = bin_hash("IND_GRAPHICS_BODY");
    let b = bin_hash("IND_PERF_SHOP_2_BODY");
    let p = scratch("game");
    put(&p, "text/english/strings.toml", &table(&[("IND_GRAPHICS_BODY", "Replaced")]));
    put(&p, "text/klingon/language.toml", &ob_asset_format::strings::render_language("Klingon"));
    put(&p, "text/klingon/strings.toml", &table(&[("IND_PERF_SHOP_2_BODY", "nuq")]));
    mount(&[("p".into(), p.clone())]);
    let with = Assets::load_for(&root, "English").expect("English with a pack");
    assert_eq!(with.strings.get(a), Some("Replaced"));
    let changed: Vec<u32> =
        with.strings.map.iter().filter(|(h, t)| plain.strings.map.get(h) != Some(t)).map(|(h, _)| *h).collect();
    assert_eq!(changed, [a], "only the replaced string differs");
    let tlh = Assets::load_for(&root, "Klingon").expect("a language a pack adds");
    assert_eq!(tlh.strings.get(b), Some("nuq"));
    assert_eq!(tlh.strings.get(a), Some("Replaced"), "the English pack text is the fallback");
    assert_eq!(tlh.strings.map.len(), plain.strings.map.len());
    assert_eq!(tlh.fonts.len(), plain.fonts.len(), "the English file's fonts");
    // Without the pack everything is the original's again.
    mount(&[]);
    let again = Assets::load_for(&root, "English").unwrap();
    assert_eq!(again.strings.map, plain.strings.map);
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn a_language_a_pack_adds_can_be_chosen_and_reads_the_english_file() {
    use crate::qol::setup::{choose_language, installed_languages, is_pack_language, text_source};
    let _l = super::super::test_lock();
    let game = scratch("game-folder");
    put(&game, "LANGUAGES/English.bin", "");
    put(&game, "LANGUAGES/German.bin", "");
    let p = scratch("lang-choose");
    put(&p, "text/klingon/language.toml", &ob_asset_format::strings::render_language("Klingon"));
    mount(&[("p".into(), p)]);
    assert_eq!(installed_languages(&game), ["English", "German", "Klingon"]);
    assert_eq!(choose_language(&game, Some("Klingon")), "Klingon");
    assert_eq!(choose_language(&game, Some("klingon")), "Klingon");
    assert_eq!(choose_language(&game, Some("German")), "German");
    assert!(is_pack_language(&game, "Klingon") && !is_pack_language(&game, "German"));
    assert_eq!((text_source(&game, "Klingon").as_str(), text_source(&game, "German").as_str()), ("English", "German"));
    assert_eq!(ob_settings::qol::language::language_support("Klingon"), ob_settings::qol::language::Support::Yes);
    // With the pack off the game's own languages are all there is, and the choice falls back to English.
    mount(&[]);
    assert_eq!(installed_languages(&game), ["English", "German"]);
    assert_eq!(choose_language(&game, Some("Klingon")), "English");
    assert!(matches!(ob_settings::qol::language::language_support("Klingon"), ob_settings::qol::language::Support::No(_)));
}
