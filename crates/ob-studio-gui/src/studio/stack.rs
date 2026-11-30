//! The Stack chip: next to a value this mod changes, how many enabled mods change the same value ("2 mods"). It is
//! the same chip on the Properties dock, the Data grid's rows and the Changes rows; it opens that value's rows on the
//! Changes page (Clashes: the original, yours, each other mod's, and who wins), where Take theirs and Keep yours are.
//! From the keyboard and the pad the focused row's menu has the same action (Show the stack).
//!
//! The count comes from the Changes page's own clashes ([`ob_studio::changes::Clash`]): every layer of the
//! player's game that gives the value, this mod's among them.

use std::collections::BTreeMap;
use std::sync::Arc;

use ob_studio::changes::{Clash, From};

use super::words;

/// One value: (kind, item key, field).
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Key {
    pub kind: String,
    pub key: String,
    pub field: String,
}

impl Key {
    pub fn new(kind: &str, key: &str, field: &str) -> Key {
        Key { kind: kind.into(), key: key.into(), field: field.into() }
    }
}

/// Which values more than one mod changes, and by how many.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Index {
    by: BTreeMap<Key, (usize, From)>,
}

impl Index {
    /// The values the clashes name: the mods that give each (a layer with no value of its own is not counted) and
    /// who wins. A value only one mod gives has no chip.
    pub fn from_clashes(clashes: &[Clash]) -> Index {
        let mut by = BTreeMap::new();
        for c in clashes {
            let n = c.stack.iter().filter(|(pack, v)| !pack.is_empty() && v.is_some()).count();
            if n >= 2 {
                by.insert(Key::new(c.kind, &c.key, &c.field), (n, c.winner.clone()));
            }
        }
        Index { by }
    }

    /// How many mods change this value (None: fewer than two do).
    pub fn count(&self, kind: &str, key: &str, field: &str) -> Option<usize> {
        self.by.get(&Key::new(kind, key, field)).map(|(n, _)| *n)
    }

    /// Who wins this value.
    pub fn winner(&self, kind: &str, key: &str, field: &str) -> Option<&From> {
        self.by.get(&Key::new(kind, key, field)).map(|(_, w)| w)
    }

    /// The first value of an item that several mods change (fields in the order the rows list them): its field and
    /// count.
    pub fn first_of(&self, kind: &str, key: &str) -> Option<(&str, usize)> {
        let mut found: Vec<(&Key, usize)> = self
            .by
            .iter()
            .filter(|(k, _)| k.kind == kind && k.key == key)
            .map(|(k, (n, _))| (k, *n))
            .collect();
        found.sort_by_key(|(k, _)| super::changes::field_rank(&k.field));
        found.first().map(|(k, n)| (k.field.as_str(), *n))
    }

    pub fn is_empty(&self) -> bool {
        self.by.is_empty()
    }
}

/// A request to show a value's stack on the Changes page.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Open(pub Key);

fn open_id() -> egui::Id {
    egui::Id::unique("studio.stack.open")
}

fn index_id() -> egui::Id {
    egui::Id::unique("studio.stack.index")
}

/// Ask Studio to show the value's stack (a chip was clicked): taken once by the shell ([`take_open`]).
pub fn open(ctx: &egui::Context, kind: &str, key: &str, field: &str) {
    ctx.data_mut(|d| d.insert_temp(open_id(), Open(Key::new(kind, key, field))));
}

/// The request posted this frame (None: no chip was used).
pub fn take_open(ctx: &egui::Context) -> Option<Open> {
    ctx.data_mut(|d| d.remove_temp::<Open>(open_id()))
}

/// Make `index` the stack of the open mod for the parts drawn on this context (the Properties dock).
pub fn publish(ctx: &egui::Context, index: Arc<Index>) {
    ctx.data_mut(|d| d.insert_temp(index_id(), index));
}

/// The stack of the open mod as published (None: no Studio around the editor, or nothing published yet).
pub fn published(ctx: &egui::Context) -> Option<Arc<Index>> {
    ctx.data(|d| d.get_temp::<Arc<Index>>(index_id()))
}

/// The chip's words ("2 mods").
pub fn chip_text(n: usize) -> String {
    words::stack_chip(n)
}

/// The chip's width in points (for the rows that lay it out by hand).
pub fn chip_width(ui: &egui::Ui, n: usize) -> f32 {
    ui.painter()
        .layout_no_wrap(chip_text(n), crate::editor::theme::font(crate::editor::theme::LABEL, 14.0), egui::Color32::WHITE)
        .size()
        .x
        + 28.0
}

/// The chip: the small button of the Changes page's rows, with a tooltip that says what it opens.
pub fn chip(ui: &mut egui::Ui, n: usize) -> egui::Response {
    let r = ui.add(super::changes::small_button(&chip_text(n), false));
    r.on_hover_text(words::stack_tip(n))
}

/// [`chip`] laid out in `at`.
pub fn chip_in(ui: &mut egui::Ui, at: egui::Rect, n: usize) -> egui::Response {
    let r = ui.put(at, super::changes::small_button(&chip_text(n), false));
    r.on_hover_text(words::stack_tip(n))
}
