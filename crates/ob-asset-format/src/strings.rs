//! The game's strings as a mod pack carries them (docs/modding/asset-format/text.md §3.2, §3.1, §3.8) and the two
//! tables translators work in: CSV and PO (docs/modding/translations.md).
//!
//! * [`parse`] / [`render`]: `text/<language>/strings.toml` (`ob.strings/1.0`). An entry that is wrong is reported and
//!   left out; the rest of the file is read.
//! * [`parse_language`]: `text/<language>/language.toml` (`ob.language/1.0`), the manifest of a language a pack adds.
//! * [`csv_write`] / [`csv_read`] and [`po_write`] / [`po_read`]: a table of strings to and from a translator's file.
//!   Each reads back what it wrote, text for text, without normalising anything.

use std::collections::HashSet;

use ob_formats::formats::hash::bin_hash;

pub const SCHEMA: &str = "ob.strings/1.0";
pub const LANGUAGE_SCHEMA: &str = "ob.language/1.0";
/// The longest text of one string (text.md §3.2).
pub const MAX_TEXT: usize = 4096;
/// The largest strings file read.
pub const MAX_BYTES: u64 = 8 << 20;

/// One string of a language: the hash of its label, the label when known, and the text the engine shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub hash: u32,
    pub label: Option<String>,
    pub text: String,
}

/// A strings file's entries in file order, each hash once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    pub entries: Vec<Entry>,
}

impl Table {
    pub fn get(&self, hash: u32) -> Option<&Entry> {
        self.entries.iter().find(|e| e.hash == hash)
    }

    /// Sets the text of `hash` (the label kept when the entry has one), appending the entry when it is new.
    pub fn set(&mut self, hash: u32, label: Option<&str>, text: &str) {
        match self.entries.iter_mut().find(|e| e.hash == hash) {
            Some(e) => {
                e.text = text.to_string();
                if e.label.is_none() {
                    e.label = label.map(str::to_string);
                }
            }
            None => self.entries.push(Entry { hash, label: label.map(str::to_string), text: text.to_string() }),
        }
    }

    pub fn remove(&mut self, hash: u32) -> bool {
        let n = self.entries.len();
        self.entries.retain(|e| e.hash != hash);
        n != self.entries.len()
    }
}

/// An entry that was left out, and why (the words name its place in the file).
pub type Skipped = (String, String);

/// The key of a label's hash as the files write it: `0x881F8EFA`.
pub fn hash_word(h: u32) -> String {
    format!("0x{h:08X}")
}

/// A hash as typed: `0x881F8EFA`, `881F8EFA` or a decimal number up to 4294967295 is not accepted (hex only).
pub fn parse_hash(s: &str) -> Option<u32> {
    let t = s.trim();
    let t = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")).unwrap_or(t);
    (!t.is_empty() && t.len() <= 8 && t.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| u32::from_str_radix(t, 16).ok())?
}

/// A label name the files accept (`[A-Za-z0-9_]{1,63}`).
pub fn valid_label(s: &str) -> bool {
    (1..=63).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

/// The hash a label names: `bin_hash` of the name, or of its upper-case form (54 of the game's own labels are
/// stored that way, text.md §2).
pub fn label_matches(label: &str, hash: u32) -> bool {
    bin_hash(label) == hash || bin_hash(&label.to_ascii_uppercase()) == hash
}

/// Why `text` cannot be a string's text.
pub fn text_problem(text: &str) -> Option<String> {
    if text.contains('\0') {
        Some("the text has a NUL".into())
    } else if text.len() > MAX_TEXT {
        Some(format!("the text is {} bytes, longer than {MAX_TEXT}", text.len()))
    } else {
        None
    }
}

/// A strings file. Whole-file errors (not TOML, another schema) are `Err`; an entry that is wrong is left out and
/// listed with the reason.
pub fn parse(text: &str) -> Result<(Table, Vec<Skipped>), String> {
    let doc: toml::Table = text.parse().map_err(|e: toml::de::Error| format!("not valid TOML: {}", e.message()))?;
    match doc.get("schema").and_then(toml::Value::as_str) {
        Some(SCHEMA) => {}
        Some(o) => return Err(format!("schema {o} is not {SCHEMA}")),
        None => return Err(format!("schema = \"{SCHEMA}\" is missing")),
    }
    let list = match doc.get("string") {
        None => return Ok((Table::default(), Vec::new())),
        Some(toml::Value::Array(a)) => a,
        Some(_) => return Err("string is not an array of tables".into()),
    };
    let (mut table, mut bad) = (Table::default(), Vec::new());
    let mut seen = HashSet::new();
    for (i, v) in list.iter().enumerate() {
        let place = format!("string {}", i + 1);
        match entry(v) {
            Ok(e) => {
                if seen.insert(e.hash) {
                    table.entries.push(e);
                } else {
                    bad.push((
                        format!("{place} ({})", hash_word(e.hash)),
                        "the hash is in the file twice; the first one counts (TXT.2)".into(),
                    ));
                }
            }
            Err((name, why)) => bad.push((name.map_or(place.clone(), |n| format!("{place} ({n})")), why)),
        }
    }
    Ok((table, bad))
}

type EntryError = (Option<String>, String);

fn entry(v: &toml::Value) -> Result<Entry, EntryError> {
    let t = v.as_table().ok_or((None, "is not a table".to_string()))?;
    let label = match t.get("label") {
        None => None,
        Some(toml::Value::String(s)) if valid_label(s) => Some(s.clone()),
        Some(_) => return Err((None, "the label is not 1 to 63 letters, digits or _".into())),
    };
    let named = label.clone();
    let wrap = |why: String| (named.clone(), why);
    let hash = match t.get("hash") {
        None => None,
        Some(toml::Value::String(s)) => {
            Some(parse_hash(s).ok_or_else(|| wrap(format!("the hash {s:?} is not 0x and up to 8 hex digits")))?)
        }
        Some(_) => return Err(wrap("the hash is not a string like 0x881F8EFA".into())),
    };
    let hash = match (hash, &label) {
        (Some(h), Some(l)) if !label_matches(l, h) => {
            return Err(wrap(format!("the label {l} does not give the hash {} (TXT.4)", hash_word(h))));
        }
        (Some(h), _) => h,
        (None, Some(l)) => bin_hash(l),
        (None, None) => return Err((None, "has neither a hash nor a label".into())),
    };
    let named = Some(label.clone().unwrap_or_else(|| hash_word(hash)));
    let wrap = |why: String| (named.clone(), why);
    if t.contains_key("bytes") {
        return Err(wrap("the byte form is not read; give `text`".into()));
    }
    match t.get("op").and_then(toml::Value::as_str) {
        None | Some("merge" | "add" | "replace") => {}
        Some("disabled") => {
            return Err(wrap("op disabled is refused: write text = \"\" to blank a string (MRG.3)".into()));
        }
        Some(o) => return Err(wrap(format!("op {o} is not merge, add or replace"))),
    }
    let text = match t.get("text") {
        Some(toml::Value::String(s)) => s.clone(),
        Some(_) => return Err(wrap("the text is not a string".into())),
        None => return Err(wrap("has no text".into())),
    };
    if let Some(why) = text_problem(&text) {
        return Err(wrap(why));
    }
    Ok(Entry { hash, label, text })
}

/// A text as a TOML basic string on one line, with escapes (text.md §3.3): quotes, backslashes, every control, and the
/// C1 controls U+0080 to U+009F as `\u00XX`.
pub fn toml_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || (0x7F..=0x9F).contains(&(c as u32)) => {
                out.push_str(&format!("\\u{:04X}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The file text of `table`: the entries in order, every one with its hash, its label when it has one, and its text.
pub fn render(table: &Table) -> String {
    let mut out = format!("schema = \"{SCHEMA}\"\n");
    for e in &table.entries {
        out.push_str("\n[[string]]\n");
        out.push_str(&format!("hash = \"{}\"\n", hash_word(e.hash)));
        if let Some(l) = &e.label {
            out.push_str(&format!("label = \"{l}\"\n"));
        }
        out.push_str(&format!("text = {}\n", toml_string(&e.text)));
    }
    out
}

/// The manifest of a language a pack adds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Language {
    /// The name players read.
    pub name: String,
    /// `player` (can be chosen), `save_text`, `labels` or `layout_test`.
    pub role: String,
}

/// Whether `s` is a language key (`[a-z][a-z0-9_]{0,31}`, text.md §2).
pub fn valid_language_key(s: &str) -> bool {
    s.len() <= 32
        && s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// A `language.toml`.
pub fn parse_language(text: &str) -> Result<Language, String> {
    let doc: toml::Table = text.parse().map_err(|e: toml::de::Error| format!("not valid TOML: {}", e.message()))?;
    match doc.get("schema").and_then(toml::Value::as_str) {
        Some(LANGUAGE_SCHEMA) => {}
        Some(o) => return Err(format!("schema {o} is not {LANGUAGE_SCHEMA}")),
        None => return Err(format!("schema = \"{LANGUAGE_SCHEMA}\" is missing")),
    }
    let name = match doc.get("name") {
        Some(toml::Value::String(s)) if !s.trim().is_empty() && s.len() <= 63 && !s.contains('\0') => {
            s.trim().to_string()
        }
        _ => return Err("name is missing or not 1 to 63 characters".into()),
    };
    let role = doc.get("role").and_then(toml::Value::as_str).unwrap_or("player").to_string();
    if !["player", "save_text", "labels", "layout_test"].contains(&role.as_str()) {
        return Err(format!("role {role} is not player, save_text, labels or layout_test"));
    }
    Ok(Language { name, role })
}

/// The `language.toml` of a language `name` a pack adds.
pub fn render_language(name: &str) -> String {
    format!("schema = \"{LANGUAGE_SCHEMA}\"\nop = \"add\"\nname = {}\nrole = \"player\"\n", toml_string(name))
}

// ---- translators' tables -------------------------------------------------------------------------------------------

/// One line of a translator's table: the string, the original's text for reference, and the text in the language
/// (empty: not translated).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub hash: u32,
    pub label: Option<String>,
    pub original: String,
    pub text: String,
}

/// What reading a translator's table gave.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Imported {
    /// The strings with a text, each hash once (a later line of one hash replaces the earlier).
    pub entries: Vec<Entry>,
    /// Lines left out as untranslated (an empty text and no `keep_empty`), and PO entries marked fuzzy.
    pub untranslated: usize,
    pub fuzzy: usize,
}

const CSV_HEAD: [&str; 4] = ["hash", "label", "original", "text"];

/// Quotes a CSV field when it needs it.
fn csv_field(s: &str, sep: char, out: &mut String) {
    if s.contains([sep, '"', '\n', '\r']) || s.starts_with(' ') || s.ends_with(' ') {
        out.push('"');
        out.push_str(&s.replace('"', "\"\""));
        out.push('"');
    } else {
        out.push_str(s);
    }
}

/// `lines` as CSV: a header row `hash,label,original,text`, one row per line, a byte-order mark first so a
/// spreadsheet opens it as UTF-8. `sep` is the field separator (`,` or `;` or a tab).
pub fn csv_write(lines: &[Line], sep: char) -> String {
    let mut out = String::from("\u{feff}");
    let row = |fields: [&str; 4], out: &mut String| {
        for (i, f) in fields.iter().enumerate() {
            if i > 0 {
                out.push(sep);
            }
            csv_field(f, sep, out);
        }
        out.push('\n');
    };
    row(CSV_HEAD, &mut out);
    for l in lines {
        row([&hash_word(l.hash), l.label.as_deref().unwrap_or(""), &l.original, &l.text], &mut out);
    }
    out
}

/// Rows of fields (quotes, doubled quotes, separators and line breaks inside quotes; `\n`, `\r\n`). Nothing is
/// trimmed. A line with nothing in it is left out; an unterminated quote is an error.
pub fn csv_rows(text: &str, sep: char) -> Result<Vec<Vec<String>>, String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (mut rows, mut row, mut field) = (Vec::new(), Vec::new(), String::new());
    let (mut quoted, mut was_quoted) = (false, false);
    let mut chars = text.chars().peekable();
    let finish = |row: &mut Vec<String>, field: &mut String, was: &mut bool, rows: &mut Vec<Vec<String>>| {
        row.push(std::mem::take(field));
        let empty = row.len() == 1 && row[0].is_empty() && !*was;
        *was = false;
        let r = std::mem::take(row);
        if !empty {
            rows.push(r);
        }
    };
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
        } else if c == '"' && field.is_empty() {
            quoted = true;
            was_quoted = true;
        } else if c == sep {
            row.push(std::mem::take(&mut field));
            was_quoted = false;
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            finish(&mut row, &mut field, &mut was_quoted, &mut rows);
        } else {
            field.push(c);
        }
    }
    if quoted {
        return Err("a quoted field is not closed".into());
    }
    if !field.is_empty() || !row.is_empty() || was_quoted {
        finish(&mut row, &mut field, &mut was_quoted, &mut rows);
    }
    Ok(rows)
}

/// Guesses the separator of a CSV text from its header line: a tab, `;` or `,`.
pub fn csv_separator(text: &str) -> char {
    let head = text.trim_start_matches('\u{feff}').lines().next().unwrap_or("");
    [',', ';', '\t'].into_iter().max_by_key(|s| head.matches(*s).count()).filter(|s| head.contains(*s)).unwrap_or(',')
}

/// The strings of a CSV table: the columns `hash` (or `label`) and `text` are read, `original` and any other column
/// are ignored. A line with an empty text counts as untranslated and is left out, unless `keep_empty`. A line that
/// cannot be read refuses the whole table, with its line number.
pub fn csv_read(text: &str, keep_empty: bool) -> Result<Imported, String> {
    let sep = csv_separator(text);
    let rows = csv_rows(text, sep)?;
    let head = rows.first().ok_or("the table is empty")?;
    let col = |w: &str| head.iter().position(|h| h.trim().eq_ignore_ascii_case(w));
    let (c_hash, c_label, c_text) = (col("hash"), col("label"), col("text"));
    let c_text = c_text.ok_or("the table has no `text` column")?;
    if c_hash.is_none() && c_label.is_none() {
        return Err("the table has no `hash` or `label` column".into());
    }
    let mut out = Imported::default();
    for (n, r) in rows.iter().enumerate().skip(1) {
        let at = |c: Option<usize>| c.and_then(|c| r.get(c)).map_or("", String::as_str);
        let (h, l, t) = (at(c_hash).trim(), at(c_label).trim(), r.get(c_text).map_or("", String::as_str));
        let line = n + 1;
        let (hash, label) = key_of(h, l).map_err(|e| format!("row {line}: {e}"))?;
        if t.is_empty() && !keep_empty {
            out.untranslated += 1;
            continue;
        }
        if let Some(why) = text_problem(t) {
            return Err(format!("row {line} ({}): {why}", hash_word(hash)));
        }
        push(&mut out.entries, Entry { hash, label, text: t.to_string() });
    }
    Ok(out)
}

/// The hash and label a table's key columns give.
fn key_of(hash: &str, label: &str) -> Result<(u32, Option<String>), String> {
    let label = (!label.is_empty()).then(|| label.to_string());
    if let Some(l) = &label
        && !valid_label(l)
    {
        return Err(format!("the label {l:?} is not 1 to 63 letters, digits or _"));
    }
    match (hash.is_empty(), &label) {
        (false, _) => {
            let h = parse_hash(hash).ok_or_else(|| format!("the hash {hash:?} is not 0x and up to 8 hex digits"))?;
            match &label {
                Some(l) if !label_matches(l, h) => {
                    Err(format!("the label {l} does not give the hash {}", hash_word(h)))
                }
                _ => Ok((h, label)),
            }
        }
        (true, Some(l)) => Ok((bin_hash(l), label)),
        (true, None) => Err("has neither a hash nor a label".into()),
    }
}

fn push(list: &mut Vec<Entry>, e: Entry) {
    match list.iter_mut().find(|x| x.hash == e.hash) {
        Some(x) => *x = e,
        None => list.push(e),
    }
}

/// A text as a PO string literal (`"..."`): C escapes for the quote, backslash and the controls that have them,
/// `\u`-free (other characters stay as they are).
fn po_quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `lines` as a PO file (GNU gettext): a header for `language`, then per string `#. label`, `msgctxt` the hash,
/// `msgid` the original's text and `msgstr` the text in the language.
pub fn po_write(lines: &[Line], language: &str) -> String {
    let mut out = String::from("msgid \"\"\nmsgstr \"\"\n");
    out.push_str("\"Content-Type: text/plain; charset=UTF-8\\n\"\n\"Content-Transfer-Encoding: 8bit\\n\"\n");
    out.push_str(&format!("\"Language: {language}\\n\"\n"));
    for l in lines {
        out.push('\n');
        if let Some(label) = &l.label {
            out.push_str(&format!("#. {label}\n"));
        }
        out.push_str(&format!(
            "msgctxt {}\nmsgid {}\nmsgstr {}\n",
            po_quote(&hash_word(l.hash)),
            po_quote(&l.original),
            po_quote(&l.text)
        ));
    }
    out
}

/// The string literals of one PO line (`msgid "a" "b"` or a continuation line `"b"`), concatenated.
fn po_literals(s: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = s.trim().chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            c if c.is_whitespace() => {}
            '"' => loop {
                match chars.next() {
                    None => return Err("a string is not closed".into()),
                    Some('"') => break,
                    Some('\\') => match chars.next() {
                        Some('n') => out.push('\n'),
                        Some('r') => out.push('\r'),
                        Some('t') => out.push('\t'),
                        Some('"') => out.push('"'),
                        Some('\\') => out.push('\\'),
                        Some(o) => {
                            out.push('\\');
                            out.push(o);
                        }
                        None => return Err("a string is not closed".into()),
                    },
                    Some(c) => out.push(c),
                }
            },
            other => return Err(format!("unexpected `{other}` outside a string")),
        }
    }
    Ok(out)
}

/// The strings of a PO file: `msgctxt` is the hash (or the label name), `msgstr` the text. An entry with an empty
/// `msgstr` is untranslated and left out (unless `keep_empty`); one marked `#, fuzzy` is left out and counted. The
/// header (an empty `msgid`) is skipped. A plural entry, or one with no `msgctxt`, refuses the file.
pub fn po_read(text: &str, keep_empty: bool) -> Result<Imported, String> {
    #[derive(Default)]
    struct Cur {
        ctxt: Option<String>,
        id: Option<String>,
        str: Option<String>,
        fuzzy: bool,
        label: Option<String>,
        field: u8,
        line: usize,
    }
    let mut out = Imported::default();
    let mut cur = Cur::default();
    let flush = |cur: &mut Cur, out: &mut Imported| -> Result<(), String> {
        let c = std::mem::take(cur);
        let Some(msgstr) = c.str else { return Ok(()) };
        let id = c.id.unwrap_or_default();
        if id.is_empty() && c.ctxt.is_none() {
            return Ok(());
        }
        let ctxt = c.ctxt.ok_or_else(|| format!("line {}: an entry has no msgctxt (the string's hash)", c.line))?;
        let (hash, label) = key_of(
            if parse_hash(&ctxt).is_some() { &ctxt } else { "" },
            if parse_hash(&ctxt).is_some() { c.label.as_deref().unwrap_or("") } else { &ctxt },
        )
        .map_err(|e| format!("line {}: {e}", c.line))?;
        if c.fuzzy {
            out.fuzzy += 1;
            return Ok(());
        }
        if msgstr.is_empty() && !keep_empty {
            out.untranslated += 1;
            return Ok(());
        }
        if let Some(why) = text_problem(&msgstr) {
            return Err(format!("line {} ({}): {why}", c.line, hash_word(hash)));
        }
        push(&mut out.entries, Entry { hash, label, text: msgstr });
        Ok(())
    };
    for (n, raw) in text.strip_prefix('\u{feff}').unwrap_or(text).lines().enumerate() {
        let line = raw.trim_end_matches('\r');
        let t = line.trim_start();
        if t.is_empty() {
            flush(&mut cur, &mut out)?;
            continue;
        }
        if let Some(rest) = t.strip_prefix("#,") {
            if rest.split(',').any(|f| f.trim() == "fuzzy") {
                cur.fuzzy = true;
            }
            continue;
        }
        if let Some(rest) = t.strip_prefix("#.") {
            let l = rest.trim();
            if valid_label(l) {
                cur.label = Some(l.to_string());
            }
            continue;
        }
        if t.starts_with('#') {
            continue;
        }
        let at = n + 1;
        let (field, rest) = if let Some(r) = t.strip_prefix("msgctxt") {
            (1, r)
        } else if t.starts_with("msgid_plural") {
            return Err(format!("line {at}: a plural entry (msgid_plural) is not a game string"));
        } else if let Some(r) = t.strip_prefix("msgid") {
            (2, r)
        } else if t.starts_with("msgstr[") {
            return Err(format!("line {at}: a plural entry (msgstr[]) is not a game string"));
        } else if let Some(r) = t.strip_prefix("msgstr") {
            (3, r)
        } else if t.starts_with('"') {
            (0, t)
        } else {
            return Err(format!("line {at}: not a PO line: {t}"));
        };
        let value = po_literals(rest).map_err(|e| format!("line {at}: {e}"))?;
        let target = if field == 0 { cur.field } else { field };
        if field == 1 || (field == 2 && cur.str.is_some()) {
            // A new entry starts at its first field after a msgstr, with no blank line between.
            if cur.str.is_some() {
                flush(&mut cur, &mut out)?;
            }
        }
        if cur.line == 0 {
            cur.line = at;
        }
        cur.field = target;
        let slot = match target {
            1 => &mut cur.ctxt,
            2 => &mut cur.id,
            3 => &mut cur.str,
            _ => return Err(format!("line {at}: a string with no msgid before it")),
        };
        if field == 0 {
            slot.get_or_insert_with(String::new).push_str(&value);
        } else {
            *slot = Some(value);
        }
    }
    flush(&mut cur, &mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests;
