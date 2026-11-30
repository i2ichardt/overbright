//! The keys a Studio page takes for itself (not the shell's table in [`super::nav::KEYS`], not the arrows, Enter,
//! Tab, Esc, Home and End that every page shares for moving): one table, so a test can check that no two meet.
//! `keys_tests` reads this table, the shell's key table, and the map editor's table (`editor::menu::KEYS`, its tools'
//! keys). A page-local key added in `shell.rs` needs a row here; a scan of the shell's key handler fails when it has none.

use egui::Key as K;

use super::nav::Key;
use super::workspace::Workspace as W;

/// One page-local key.
#[derive(Clone, Copy, Debug)]
pub struct Local {
    /// The workspaces where it is read.
    pub on: &'static [W],
    pub key: Key,
    pub what: &'static str,
    /// The key is also one of the map editor's (a tool workspace hosts it): it is taken only while the page's own rows
    /// have the focus, and the editor then never sees it.
    pub over_editor: bool,
}

const fn ctrl(key: K) -> Key {
    Key { key, ctrl: true, shift: false, alt: false }
}
const fn shift(key: K) -> Key {
    Key { key, ctrl: false, shift: true, alt: false }
}
const fn plain(key: K) -> Key {
    Key { key, ctrl: false, shift: false, alt: false }
}

/// The Browser's keys: in its workspace, and in the Browser tab of a tool workspace's dock while that has the focus.
const BROWSER: &[W] = &[W::Browser, W::World, W::Races, W::Runs];

pub const LOCAL: &[Local] = &[
    Local { on: &[W::Data], key: ctrl(K::A), what: "Select every cell", over_editor: false },
    Local { on: &[W::Data], key: ctrl(K::E), what: "Export the records", over_editor: false },
    Local { on: &[W::Data], key: ctrl(K::I), what: "Import records", over_editor: false },
    Local {
        on: &[W::Data],
        key: Key { key: K::L, ctrl: true, shift: true, alt: false },
        what: "Strings: add a language",
        over_editor: false,
    },
    Local {
        on: &[W::Data],
        key: Key { key: K::N, ctrl: true, shift: true, alt: false },
        what: "Strings: add a string",
        over_editor: false,
    },
    Local { on: &[W::Data], key: plain(K::PageUp), what: "Dyno: the previous car", over_editor: false },
    Local { on: &[W::Data], key: plain(K::PageDown), what: "Dyno: the next car", over_editor: false },
    Local { on: BROWSER, key: ctrl(K::E), what: "Export the shown item", over_editor: false },
    Local { on: BROWSER, key: Key { key: K::E, ctrl: true, shift: true, alt: false }, what: "Export the area", over_editor: false },
    Local { on: BROWSER, key: ctrl(K::I), what: "Import", over_editor: false },
    Local { on: &[W::Looks], key: ctrl(K::B), what: "Show a blank picture", over_editor: false },
    Local { on: &[W::Looks], key: ctrl(K::P), what: "Pick a surface in the world", over_editor: false },
    Local { on: &[W::Looks], key: ctrl(K::R), what: "Swap the sides of the before / after", over_editor: false },
    Local { on: &[W::Looks], key: ctrl(K::T), what: "Slider or side by side", over_editor: false },
    Local { on: &[W::Runs], key: plain(K::C), what: "Compare with the run shown", over_editor: true },
    Local { on: &[W::Runs], key: plain(K::R), what: "Replay check", over_editor: false },
    Local { on: &[W::Runs], key: plain(K::T), what: "Take over here", over_editor: true },
    Local { on: &[W::Runs], key: plain(K::G), what: "Race against it", over_editor: true },
    Local { on: &[W::Runs], key: plain(K::M), what: "Make a race", over_editor: false },
    Local { on: &[W::Runs], key: plain(K::F2), what: "Rename", over_editor: false },
    Local { on: &[W::Runs], key: plain(K::Delete), what: "Delete", over_editor: true },
];

/// The keys every page shares for moving about (not page-local).
pub const SHARED: [K; 8] = [K::ArrowUp, K::ArrowDown, K::ArrowLeft, K::ArrowRight, K::Enter, K::Tab, K::Escape, K::Home];

/// Where the shell and the map editor both read a chord and the shell's wins (or both do the same thing): the chord, and why.
pub const SHELL_OVER_EDITOR: &[(Key, &str)] = &[
    (ctrl(K::D), "Studio's Changes page; the editor's Duplicate stays in its Edit menu and the prop menu"),
    (ctrl(K::N), "Studio's New mod dialog"),
    (ctrl(K::Z), "undo: the shell hands it to the editor"),
    (ctrl(K::Y), "redo: the shell hands it to the editor"),
    (plain(K::F5), "Test: the shell starts the test game"),
    (plain(K::Escape), "back one level: the editor takes it when its own state is what is open"),
    (plain(K::Enter), "select / confirm: the focused control's"),
    (plain(K::ArrowUp), "moves the focus; the editor's own Up / Down step the simulation's lines when its timeline has the focus"),
    (plain(K::ArrowDown), "moves the focus; the editor's own Up / Down step the simulation's lines when its timeline has the focus"),
    (plain(K::ArrowLeft), "changes the focused choice; the editor's own Left / Right step the simulation when its timeline has the focus"),
    (plain(K::ArrowRight), "changes the focused choice; the editor's own Left / Right step the simulation when its timeline has the focus"),
    (shift(K::ArrowLeft), "changes the focused choice; the editor's own steps a second on its timeline"),
];
