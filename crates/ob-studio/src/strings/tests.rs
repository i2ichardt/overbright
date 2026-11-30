use super::*;
use ob_formats::formats::hash::bin_hash;

fn orig(l: &str, t: &str) -> Original {
    Original { hash: bin_hash(l), label: Some(l.into()), text: t.into() }
}

fn edit(key: &str, text: &str) -> CellEdit {
    CellEdit { key: key.into(), field: "text", text: text.into() }
}

#[test]
fn rows_say_where_each_text_comes_from() {
    let o = vec![orig("A", "a"), orig("B", "b"), orig("C", "c")];
    let mut mine = Table::default();
    mine.set(bin_hash("A"), Some("A"), "mine A");
    mine.set(bin_hash("B"), Some("B"), "mine B");
    mine.set(bin_hash("NEW"), Some("NEW"), "added");
    let mut strong = Table::default();
    strong.set(bin_hash("B"), None, "strong B");
    let r = rows(&o, &mine, &[("strong".into(), strong)]);
    let text = |i: usize| r[i].values.iter().find(|v| v.field == "text").unwrap().clone();
    assert_eq!((text(0).from, text(0).game.as_ref().and_then(|v| v.as_str())), (From::Yours, Some("mine A")));
    assert_eq!((text(1).from, text(1).yours.is_some()), (From::Other("strong".into()), true));
    assert_eq!(text(2).from, From::Original);
    assert!(r[3].added && text(3).original.is_none());
    assert_eq!(r[0].key, format!("strings:0x{:08X}", bin_hash("A")));
}

#[test]
fn edits_are_all_or_none_and_the_original_again_leaves_no_entry() {
    let o = vec![orig("A", "a")];
    let f = Table::default();
    let ok = plan(&f, &o, &[edit("strings:A", "x"), edit("strings:NEW_LABEL", "y")]).unwrap();
    assert_eq!(ok.entries.len(), 2);
    assert_eq!(ok.get(bin_hash("NEW_LABEL")).unwrap().text, "y");
    let bad = plan(&f, &o, &[edit("strings:A", "x"), edit("strings:0x5", "z"), edit("strings:A", "a\0")]).unwrap_err();
    assert_eq!(bad.len(), 2);
    let back = plan(&ok, &o, &[edit("strings:A", "a")]).unwrap();
    assert!(back.get(bin_hash("A")).is_none() && back.get(bin_hash("NEW_LABEL")).is_some());
}

#[test]
fn the_history_items_round_trip() {
    let mut t = Table::default();
    t.set(bin_hash("A"), Some("A"), "line\nbreak \"q\"");
    t.set(7, None, "");
    let text = write(&t);
    let list = items(&text).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(join(&list).unwrap(), text);
    assert_eq!(items("").unwrap(), vec![]);
    assert!(check("= nope").is_err());
    assert_eq!(language_of_file("text/german/strings.toml"), Some("german"));
    assert_eq!(language_of_file("text/german/language.toml"), None);
}

#[test]
fn a_translators_table_round_trips_through_csv_and_po() {
    let o = vec![orig("A", "Hello, \"you\""), orig("B", "two\nlines"), orig("C", "c")];
    let mut mine = Table::default();
    mine.set(bin_hash("A"), Some("A"), "Hallo, \"du\"");
    mine.set(bin_hash("B"), Some("B"), "zwei\nZeilen");
    for po in [false, true] {
        let ls = lines(&o, &mine, false);
        assert_eq!(ls.len(), 3);
        let text = export(&ls, "german", po);
        let got = import(&text, po, false).unwrap();
        assert_eq!((got.entries.len(), got.untranslated), (2, 1), "po={po}");
        let file = plan(&Table::default(), &o, &edits_of(&got, &Table::default(), &o)).unwrap();
        assert_eq!(file.entries.len(), 2);
        assert_eq!(file.get(bin_hash("B")).unwrap().text, "zwei\nZeilen");
        assert_eq!(write(&file), write(&mine), "po={po}: the same file comes back");
    }
    assert_eq!(lines(&o, &mine, true).len(), 2);
    assert!(is_po("x/de.PO") && !is_po("x.csv"));
}
