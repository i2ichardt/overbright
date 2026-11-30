//! The words on buttons, menu items and legends that the launcher, the map
//! editor and Studio share, so one action reads the same everywhere
//! (docs/STYLE.md: plain words, one word per action).
//!
//! A screen names its own words where an action is its own ("Rename…",
//! "Test race"); a word the programs share comes from here.

/// Leave this screen or dialog (the pad's B, Escape).
pub const BACK: &str = "Back";
/// Drop what the dialog would do.
pub const CANCEL: &str = "Cancel";
pub const SHARE: &str = "Share";
/// The question before sharing while a test run leaves props out (Studio, Test without selected props).
pub fn left_out_line(n: usize) -> String {
    format!("{n} prop{} left out of the running test. They stay in what you share.", if n == 1 { " is" } else { "s are" })
}
/// Close a message.
pub const OK: &str = "OK";
/// Take the item or place the cursor is on (the pad's A, Enter).
pub const SELECT: &str = "Select";
/// Open a file, a folder or a picked item.
pub const OPEN: &str = "Open";
/// Write the changes.
pub const SAVE: &str = "Save";
/// Close the program.
pub const QUIT: &str = "Quit";
/// Take back the last step.
pub const UNDO: &str = "Undo";
/// Make the step Undo took back again.
pub const REDO: &str = "Redo";
/// Remove the item (asks first where it cannot be undone).
pub const DELETE: &str = "Delete";
/// Make a copy of the item.
pub const DUPLICATE: &str = "Duplicate";
/// Give the item a new name.
pub const RENAME: &str = "Rename";
/// Make the new thing a dialog describes (a mod, a race).
pub const CREATE: &str = "Create";
/// Bring back what was kept (a backup, unsaved changes).
pub const RESTORE: &str = "Restore";

/// Every shared word, in the order above.
pub const ALL: &[&str] =
    &[BACK, CANCEL, OK, SELECT, OPEN, SAVE, QUIT, UNDO, REDO, DELETE, DUPLICATE, RENAME, CREATE, RESTORE];

/// The question before a mod with textures from the original game's pixels is exported (Studio's Mod page,
/// the launcher's Map mods export): its title and its yes.
pub const DERIVED_TITLE: &str = "Made from the original game";
pub const EXPORT_ANYWAY: &str = "Export anyway";

/// The words in another language (docs/modding/translations.md): the English text of a word is its key, and a
/// language's table gives the text to show instead. A word the table lacks shows in English, so a partial table
/// is a working one and with no table every word is as written here.
mod translated {
    use std::borrow::Cow;
    use std::collections::HashMap;
    use std::sync::RwLock;
    use std::sync::atomic::{AtomicBool, Ordering};

    static ON: AtomicBool = AtomicBool::new(false);
    static TABLE: RwLock<Option<HashMap<String, String>>> = RwLock::new(None);
    /// The translated words handed out as `&'static str` ([`tr_static`]), by their English text. Each word is
    /// leaked once per table put in force: a table is installed once at a program's start, so this stays small.
    static STATIC: RwLock<Option<HashMap<&'static str, &'static str>>> = RwLock::new(None);

    /// Puts a language's table in force; an empty one is no table.
    pub fn set_table(t: HashMap<String, String>) {
        ON.store(!t.is_empty(), Ordering::Release);
        *TABLE.write().unwrap_or_else(|e| e.into_inner()) = (!t.is_empty()).then_some(t);
        *STATIC.write().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// [`tr`] for a word that lives for the whole program (a `const` of a words table), as a `&'static str` so it
    /// goes wherever the English constant did. With no table it is `english` itself, after one flag read.
    pub fn tr_static(english: &'static str) -> &'static str {
        if !ON.load(Ordering::Acquire) {
            return english;
        }
        if let Some(t) = STATIC.read().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(english)) {
            return t;
        }
        let word: &'static str = match tr(english) {
            Cow::Borrowed(_) => english,
            Cow::Owned(s) => Box::leak(s.into_boxed_str()),
        };
        STATIC.write().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).insert(english, word);
        word
    }

    /// The word as the language writes it, else `english` itself.
    pub fn tr(english: &str) -> Cow<'_, str> {
        if !ON.load(Ordering::Acquire) {
            return Cow::Borrowed(english);
        }
        match TABLE.read().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|t| t.get(english)) {
            Some(t) => Cow::Owned(t.clone()),
            None => Cow::Borrowed(english),
        }
    }
}
pub use translated::{set_table, tr, tr_static};

/// A shared word as the language writes it (short for [`tr_static`], for use at the place the word is shown).
pub fn t(english: &'static str) -> &'static str {
    tr_static(english)
}

#[cfg(test)]
mod tests {
    use super::ALL;

    #[test]
    fn a_table_translates_what_it_has_and_leaves_the_rest_in_english() {
        static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _l = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(super::tr("Back"), "Back");
        super::set_table([("Back".to_string(), "Zurück".to_string())].into());
        assert_eq!(super::tr("Back"), "Zurück");
        assert_eq!(super::tr("Cancel"), "Cancel");
        assert_eq!(super::t("Back"), "Zurück");
        assert_eq!(super::t("Cancel"), "Cancel");
        super::set_table(Default::default());
        assert_eq!(super::tr("Back"), "Back");
        assert_eq!(super::t("Back"), "Back");
    }

    #[test]
    fn each_word_is_one_short_capitalised_word() {
        for (i, w) in ALL.iter().enumerate() {
            assert!(!w.is_empty() && w.len() <= 12 && !w.contains(' '), "{w}");
            assert!(w.chars().next().unwrap().is_ascii_uppercase(), "{w}");
            assert!(!ALL[..i].contains(w), "{w} twice");
        }
    }
}
