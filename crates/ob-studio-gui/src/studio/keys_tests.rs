//! No two shortcuts meet: the shell's key table, every page's own keys ([`super::keymap::LOCAL`]) and the map
//! editor's table and tool keys, checked against each other for every workspace.

use super::keymap::{LOCAL, SHARED, SHELL_OVER_EDITOR};
use super::nav::{KEYS, Key, key_command};
use super::workspace::{Kind, Workspace};
use crate::editor::menu::{KEYS as EDITOR_KEYS, Tool};

fn text(k: Key) -> String {
    format!("{}{}{}{}", if k.ctrl { "Ctrl+" } else { "" }, if k.shift { "Shift+" } else { "" }, if k.alt { "Alt+" } else { "" }, k.key.name())
}

/// The chords of one editor key cell ("Ctrl+Z, Ctrl+Y (Ctrl+Shift+Z)", "[ / ]", "Esc, Backspace"). A binding that
/// needs the mouse held or the wheel gives none (its letters are not free-standing keys).
fn editor_chords(cell: &str) -> Vec<Key> {
    let low = cell.to_ascii_lowercase();
    if ["rmb", "lmb", "wheel", "drag", "while flying", "click"].iter().any(|w| low.contains(w)) {
        return vec![];
    }
    let mut out = vec![];
    for part in cell.replace(['(', ')'], ",").split([',', '/']) {
        let part = part.trim();
        let (mut ctrl, mut shift, mut alt) = (false, false, false);
        let mut rest = part;
        loop {
            if let Some(r) = rest.strip_prefix("Ctrl+") {
                (ctrl, rest) = (true, r);
            } else if let Some(r) = rest.strip_prefix("Shift+") {
                (shift, rest) = (true, r);
            } else if let Some(r) = rest.strip_prefix("Alt+") {
                (alt, rest) = (true, r);
            } else {
                break;
            }
        }
        let rest = if rest.trim() == "Del" { "Delete" } else { rest.trim() };
        if let Some(key) = egui::Key::from_name(rest) {
            out.push(Key { key, ctrl, shift, alt });
        }
    }
    out
}

/// Every chord of the map editor: its key table and its tools' keys.
fn editor_all() -> Vec<(Key, String)> {
    let mut v: Vec<(Key, String)> = vec![];
    for b in EDITOR_KEYS {
        for c in editor_chords(b.keys) {
            v.push((c, b.what.to_string()));
        }
    }
    for t in Tool::ALL {
        v.push((Key { key: t.key(), ctrl: false, shift: false, alt: false }, format!("the {} tool", t.name())));
    }
    v
}

fn shell_chords() -> Vec<Key> {
    let mut v = vec![];
    for key in egui::Key::ALL {
        for bits in 0..8 {
            let k = Key { key: *key, ctrl: bits & 1 != 0, shift: bits & 2 != 0, alt: bits & 4 != 0 };
            if key_command(k).is_some() {
                v.push(k);
            }
        }
    }
    v
}

#[test]
fn the_editor_table_parses_into_chords() {
    let c = editor_chords("Ctrl+Z, Ctrl+Y (Ctrl+Shift+Z)");
    assert_eq!(c.len(), 3);
    assert!(c.iter().any(|k| k.key == egui::Key::Z && k.ctrl && k.shift));
    assert!(editor_chords("RMB + W A S D").is_empty());
    assert!(editor_all().len() > 25);
}

/// Within one workspace no page-local chord is twice in the table, and a workspace's rows never take a chord the
/// shell has (the shell reads it first: the page would never see it).
#[test]
fn no_two_local_keys_meet_and_none_is_the_shells() {
    let shell = shell_chords();
    assert!(shell.len() > 20, "the shell's chords were found");
    // The pop-out and shading keys are in the shell's table, so every page and the editor are checked against them.
    let has = |key: egui::Key, ctrl: bool, shift: bool| shell.iter().any(|k| k.key == key && k.ctrl == ctrl && k.shift == shift && !k.alt);
    assert!(has(egui::Key::F8, false, false) && has(egui::Key::P, true, true));
    for w in Workspace::ALL {
        let here: Vec<_> = LOCAL.iter().filter(|l| l.on.contains(&w)).collect();
        for (i, a) in here.iter().enumerate() {
            for b in &here[i + 1..] {
                assert!(a.key != b.key, "{w:?}: {} is both '{}' and '{}'", text(a.key), a.what, b.what);
            }
            assert!(!shell.contains(&a.key), "{w:?}: {} ('{}') is a key of the shell", text(a.key), a.what);
            assert!(!SHARED.contains(&a.key.key) || a.key.ctrl, "{w:?}: {} is a moving key every page shares", text(a.key));
        }
    }
    // The shell's key table words each chord once (the table Help lists).
    for (i, r) in KEYS.iter().enumerate() {
        assert!(!KEYS[i + 1..].iter().any(|o| o.keys == r.keys), "{} is on two commands", r.keys);
    }
}

/// A page's key that is also an editor key is declared (`over_editor`) on a tool workspace, and a declaration is not
/// stale: the editor really has the chord.
#[test]
fn a_page_key_that_is_an_editors_is_declared_and_a_declaration_is_true() {
    let editor = editor_all();
    for l in LOCAL {
        let hosts_editor = l.on.iter().any(|w| w.kind() == Kind::Tool);
        let clash = editor.iter().find(|(k, _)| *k == l.key);
        match (hosts_editor, clash, l.over_editor) {
            (true, Some((_, what)), false) => {
                panic!("{} ('{}') is also the editor's '{what}' on a tool workspace: declare it over_editor", text(l.key), l.what)
            }
            (_, None, true) => panic!("{} ('{}') says over_editor, but the editor has no such key", text(l.key), l.what),
            (false, Some(_), true) => panic!("{} ('{}') is over_editor on no tool workspace", text(l.key), l.what),
            _ => {}
        }
    }
}

/// The shell's chords that the editor reads too are the documented ones, no more and no fewer.
#[test]
fn the_shell_and_the_editor_share_only_the_documented_chords() {
    let editor = editor_all();
    let mut meet: Vec<Key> = shell_chords().into_iter().filter(|k| editor.iter().any(|(e, _)| e == k)).collect();
    meet.sort_by_key(|k| text(*k));
    let mut known: Vec<Key> = SHELL_OVER_EDITOR.iter().map(|(k, _)| *k).collect();
    known.sort_by_key(|k| text(*k));
    assert_eq!(
        meet.iter().map(|k| text(*k)).collect::<Vec<_>>(),
        known.iter().map(|k| text(*k)).collect::<Vec<_>>(),
        "the shell and the map editor read the same chords: document each in keymap::SHELL_OVER_EDITOR"
    );
}

/// The keys the page-local rows of `shell.rs` take are all in the table: a scan of the key handler for the keys
/// of every page that is not the shared moving keys or the text-editing set.
#[test]
fn every_key_the_shell_takes_for_a_page_is_in_the_table() {
    let src = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/studio/shell.rs")).unwrap();
    let from = src.find("raw.events.retain(|e| match e {").expect("the key handler");
    let to = from + src[from..].find("\n        });").expect("its end");
    let block = &src[from..to];
    // Text editing and the plain movement keys are not page keys.
    let editing = ["A", "C", "V", "X", "Z", "Y"];
    let moving = ["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Enter", "Tab", "Escape", "Home", "End"];
    let mut found = std::collections::BTreeSet::new();
    let mut rest = block;
    while let Some(i) = rest.find("egui::Key::") {
        rest = &rest[i + "egui::Key::".len()..];
        let name: String = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
        found.insert(name);
    }
    let table: std::collections::BTreeSet<String> = LOCAL.iter().map(|l| l.key.key.name().to_string()).collect();
    for name in found {
        if moving.contains(&name.as_str()) || (editing.contains(&name.as_str()) && !table.contains(&name)) {
            continue;
        }
        assert!(table.contains(&name), "the shell takes the key {name} for a page: add it to keymap::LOCAL");
    }
}
