use super::*;

fn sample() -> Vec<Line> {
    vec![
        Line {
            hash: bin_hash("DEFAULT_STRING"),
            label: Some("DEFAULT_STRING".into()),
            original: "Demo, \"text\"".into(),
            text: "Zeile 1\nZeile 2, \"zwei\"\r\n\tEnde\u{85}".into(),
        },
        Line { hash: 0x1, label: None, original: " lead and trail ".into(), text: "  spaces  ".into() },
        Line {
            hash: bin_hash("X_1"),
            label: Some("X_1".into()),
            original: "back\\slash".into(),
            text: "Zürich ™ – ü".into(),
        },
    ]
}

fn entries(lines: &[Line]) -> Vec<Entry> {
    lines.iter().map(|l| Entry { hash: l.hash, label: l.label.clone(), text: l.text.clone() }).collect()
}

#[test]
fn a_file_reads_back_what_was_written() {
    let t = Table { entries: entries(&sample()) };
    let text = render(&t);
    let (back, bad) = parse(&text).unwrap();
    assert!(bad.is_empty(), "{bad:?}");
    assert_eq!(back, t);
    assert_eq!(render(&back), text);
    assert!(text.contains("\\u0085"), "C1 controls are escapes");
}

#[test]
fn a_wrong_entry_is_left_out_with_its_reason() {
    let text = "schema = \"ob.strings/1.0\"\n\
        [[string]]\nhash = \"0x881F8EFA\"\nlabel = \"DEFAULT_STRING\"\ntext = \"ok\"\n\
        [[string]]\nhash = \"0x881F8EFA\"\ntext = \"twice\"\n\
        [[string]]\nhash = \"0x00000001\"\nlabel = \"DEFAULT_STRING\"\ntext = \"mismatch\"\n\
        [[string]]\nlabel = \"DEFAULT_STRING\"\nbytes = \"hex:41\"\n\
        [[string]]\nlabel = \"IND_X\"\ntext = \"by name\"\n\
        [[string]]\nhash = \"zz\"\ntext = \"x\"\n\
        [[string]]\nhash = \"0x00000002\"\nop = \"disabled\"\ntext = \"x\"\n\
        [[string]]\nhash = \"0x00000003\"\ntext = \"a\\u0000b\"\n";
    let (t, bad) = parse(text).unwrap();
    assert_eq!(t.entries.len(), 2);
    assert_eq!(t.entries[1].hash, bin_hash("IND_X"));
    assert_eq!(bad.len(), 6, "{bad:?}");
    assert!(parse("schema = \"ob.strings/2.0\"").is_err());
    assert!(parse("[[string]]").is_err());
    assert!(parse("= not toml").is_err());
}

#[test]
fn csv_round_trips_every_awkward_text() {
    let lines = sample();
    for sep in [',', ';', '\t'] {
        let csv = csv_write(&lines, sep);
        let got = csv_read(&csv, false).unwrap();
        assert_eq!(got.entries, entries(&lines), "separator {sep:?}");
    }
}

#[test]
fn csv_untranslated_lines_are_left_out_unless_kept() {
    let mut lines = sample();
    lines[1].text.clear();
    let csv = csv_write(&lines, ',');
    let got = csv_read(&csv, false).unwrap();
    assert_eq!((got.entries.len(), got.untranslated), (2, 1));
    let kept = csv_read(&csv, true).unwrap();
    assert_eq!(kept.entries, entries(&lines));
    assert!(csv_read("hash,label\n0x1,A\n", false).is_err());
    assert!(csv_read("hash,text\n\"0x1,x\n", false).is_err());
    assert!(csv_read("hash,text\nnothex,x\n", false).unwrap_err().contains("row 2"));
}

#[test]
fn csv_reads_a_spreadsheets_crlf_and_label_only_rows() {
    let got = csv_read("\u{feff}label;text\r\nIND_X;Hallo\r\n", false).unwrap();
    assert_eq!(got.entries[0].hash, bin_hash("IND_X"));
    assert_eq!(got.entries[0].text, "Hallo");
}

#[test]
fn po_round_trips_every_awkward_text() {
    let lines = sample();
    let po = po_write(&lines, "german");
    let got = po_read(&po, false).unwrap();
    assert_eq!(got.entries.len(), 3);
    for (g, l) in got.entries.iter().zip(&lines) {
        assert_eq!((g.hash, &g.text), (l.hash, &l.text));
    }
    assert_eq!(got.entries[0].label.as_deref(), Some("DEFAULT_STRING"));
}

#[test]
fn po_handles_fuzzy_untranslated_continuations_and_plurals() {
    let po = "msgid \"\"\nmsgstr \"\"\n\"Language: de\\n\"\n\n\
        #, fuzzy\nmsgctxt \"0x00000001\"\nmsgid \"a\"\nmsgstr \"b\"\n\n\
        msgctxt \"0x00000002\"\nmsgid \"a\"\nmsgstr \"\"\n\n\
        msgctxt \"0x00000003\"\nmsgid \"a\"\nmsgstr \"\"\n\"line one\\n\"\n\"line two\"\n";
    let got = po_read(po, false).unwrap();
    assert_eq!((got.fuzzy, got.untranslated, got.entries.len()), (1, 1, 1));
    assert_eq!(got.entries[0].text, "line one\nline two");
    assert!(po_read("msgctxt \"0x1\"\nmsgid \"a\"\nmsgid_plural \"b\"\nmsgstr[0] \"c\"\n", false).is_err());
    assert!(po_read("msgid \"a\"\nmsgstr \"b\"\n", false).is_err());
}

#[test]
fn a_language_manifest_reads() {
    let l = parse_language(&render_language("Klingon")).unwrap();
    assert_eq!((l.name.as_str(), l.role.as_str()), ("Klingon", "player"));
    assert!(parse_language("schema = \"ob.language/1.0\"").is_err());
    assert!(valid_language_key("klingon_2") && !valid_language_key("Klingon") && !valid_language_key("_x"));
}
