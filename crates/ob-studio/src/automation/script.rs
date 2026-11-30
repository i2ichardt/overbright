//! Any edit as a command line, and a pasted line run as one step (`history show --script`, `script run`, the window's
//! Copy as script line).
//!
//! Every step made by a command, an agent, a template or the window's editing is recorded with the words of the
//! command that makes the same edit (`.editor/script-lines.jsonl`, local to the computer like the rest of
//! `.editor/`). A step made through an operation is written as the command of the same name (`props move`) when that
//! command reads back to the same operation, and else as `edit group` carrying the operation as JSON, so every
//! operation of the editor has a line. A step the editor made by changing the mod's data directly, without one
//! operation, has none, and says so.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

use ob_map::tools::map::format::MapMod;
use ob_map::tools::map::ops::Op;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::registry::{self, Command};

/// The log's file name, in the mod's editor folder.
pub const FILE: &str = "script-lines.jsonl";
/// The program's name in a copied line.
pub const PROGRAM: &str = "overbright-studio-cli";

#[derive(Serialize, Deserialize)]
struct Rec {
    seq: u64,
    words: Vec<String>,
}

/// Record the words of the command that made step `seq`.
pub fn record(edir: &Path, seq: u64, words: &[String]) -> std::io::Result<()> {
    std::fs::create_dir_all(edir)?;
    let mut line = serde_json::to_string(&Rec { seq, words: words.to_vec() }).unwrap_or_default();
    line.push('\n');
    std::fs::OpenOptions::new().create(true).append(true).open(edir.join(FILE))?.write_all(line.as_bytes())
}

/// The recorded lines by step (a later record of a step replaces an earlier one).
pub fn read(edir: &Path) -> BTreeMap<u64, Vec<String>> {
    let text = std::fs::read_to_string(edir.join(FILE)).unwrap_or_default();
    text.lines().filter_map(|l| serde_json::from_str::<Rec>(l).ok()).map(|r| (r.seq, r.words)).collect()
}

// ---- words and shells ---------------------------------------------------------------------------------------------

fn plain(c: char) -> bool {
    c.is_ascii_alphanumeric() || "_./:=,@%+-".contains(c)
}

/// One word as a POSIX shell takes it back.
pub fn quote(w: &str) -> String {
    if !w.is_empty() && w.chars().all(plain) {
        w.to_string()
    } else {
        format!("'{}'", w.replace('\'', "'\\''"))
    }
}

/// A line cut into words as a POSIX shell does (single and double quotes, backslash).
pub fn split(text: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut started = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                started = true;
                loop {
                    match chars.next() {
                        Some('\'') => break,
                        Some(x) => cur.push(x),
                        None => return Err("a ' is not closed".into()),
                    }
                }
            }
            '"' => {
                started = true;
                loop {
                    match chars.next() {
                        Some('"') => break,
                        Some('\\') if matches!(chars.peek(), Some('"' | '\\' | '$' | '`')) => cur.push(chars.next().unwrap_or('\\')),
                        Some(x) => cur.push(x),
                        None => return Err("a \" is not closed".into()),
                    }
                }
            }
            '\\' => {
                started = true;
                match chars.next() {
                    Some('\n') => {}
                    Some(x) => cur.push(x),
                    None => cur.push('\\'),
                }
            }
            c if c.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut cur));
                    started = false;
                }
            }
            c => {
                started = true;
                cur.push(c);
            }
        }
    }
    if started {
        words.push(cur);
    }
    Ok(words)
}

/// A recorded line as it is copied: the program, the words, and the mod.
pub fn display(words: &[String], mod_dir: &Path) -> String {
    let mut s = PROGRAM.to_string();
    for w in words {
        s.push(' ');
        s.push_str(&quote(w));
    }
    s.push_str(" --mod ");
    s.push_str(&quote(&mod_dir.to_string_lossy()));
    s
}

/// The words of a pasted line: the program's name and the flags that name the mod or ask for JSON left off (the line
/// runs on the open mod).
pub fn clean(text: &str) -> Result<Vec<String>, String> {
    let mut words = split(text.trim())?;
    if words.first().is_some_and(|w| Path::new(w).file_stem().is_some_and(|s| s == PROGRAM)) {
        words.remove(0);
    }
    let mut out = Vec::new();
    let mut it = words.into_iter();
    while let Some(w) = it.next() {
        if w == "--mod" {
            it.next();
        } else if w.starts_with("--mod=") || w == "--json" {
        } else {
            out.push(w);
        }
    }
    if out.is_empty() {
        return Err("the line has no command".into());
    }
    Ok(out)
}

// ---- a command's words ---------------------------------------------------------------------------------------------

fn flag_value(key: &str, ty: &str, v: &Value) -> Option<String> {
    // A point as `x,y,z`, as it is typed.
    if let Value::Array(a) = v
        && ty == "vec3"
        && a.len() == 3
        && a.iter().all(Value::is_number)
    {
        return Some(a.iter().map(Value::to_string).collect::<Vec<_>>().join(","));
    }
    Some(match v {
        Value::String(s) => s.clone(),
        Value::Object(o) if key == "key" && o.len() == 1 && o.contains_key("added") => format!("added:{}", o["added"].as_str()?),
        other => other.to_string(),
    })
}

/// The words that run `cmd` with `args` (the command's words, then a flag for each argument given).
pub fn words_of(cmd: &Command, args: &BTreeMap<String, Value>) -> Vec<String> {
    let mut out: Vec<String> = cmd.name.split('.').map(str::to_string).collect();
    for f in cmd.args {
        let Some(v) = args.get(f.key) else { continue };
        if registry::type_name(&f.ty) == "bool" {
            match v.as_bool() {
                Some(true) => out.push(format!("--{}", f.key)),
                Some(false) => out.push(format!("--{}=false", f.key)),
                None => {}
            }
        } else if let Some(t) = flag_value(f.key, &registry::type_name(&f.ty), v) {
            out.push(format!("--{}", f.key));
            out.push(t);
        }
    }
    out
}

/// Whether `words` read back as `cmd` with exactly `args`.
fn reads_back(words: &[String], cmd: &Command, args: &BTreeMap<String, Value>) -> bool {
    crate::cli::args::parse(words).is_ok_and(|l| l.command.is_some_and(|c| c.name == cmd.name) && &l.args == args)
}

/// The words that make the edit `op` (as its JSON): the command of its name when that reads back to the same edit,
/// else `edit group` with the edit as JSON.
pub fn words_of_op(op: &Value) -> Vec<String> {
    if let Ok(parsed) = serde_json::from_value::<Op>(op.clone())
        && let Some(cmd) = registry::command(registry::command_of(&parsed))
        && let Some(o) = op.as_object()
    {
        let args: BTreeMap<String, Value> =
            cmd.args.iter().filter_map(|f| o.get(f.key).map(|v| (f.key.to_string(), v.clone()))).collect();
        // A command whose needed argument the edit does not have under that name (a point's part) has no verb here.
        let complete = cmd.args.iter().all(|f| !matches!(f.req, registry::Req::Yes | registry::Req::YesAs(_)) || args.contains_key(f.key));
        let words = words_of(cmd, &args);
        let same = complete && crate::cli::ops::request(cmd.name, &args, &MapMod::default(), Path::new("")).is_ok_and(|r| &r == op);
        if same && reads_back(&words, cmd, &args) {
            return words;
        }
    }
    let label = op.get("label").and_then(Value::as_str).map_or_else(|| "Edit".to_string(), str::to_string);
    let ops = if op.get("op").and_then(Value::as_str) == Some("group") {
        op.get("ops").cloned().unwrap_or(json!([]))
    } else {
        json!([op])
    };
    let cmd = registry::command("edit.group").expect("edit.group is a command");
    let args = BTreeMap::from([("label".to_string(), json!(label)), ("ops".to_string(), ops)]);
    words_of(cmd, &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_split_and_quote_back() {
        for w in ["plain", "with space", "it's", "", "{\"a\": [1, 2]}", "back\\slash", "$x `y` \"z\""] {
            assert_eq!(split(&quote(w)).unwrap(), vec![w.to_string()], "{w}");
        }
        assert_eq!(split("a  'b c' \"d\\\"e\" f\\ g").unwrap(), ["a", "b c", "d\"e", "f g"]);
        assert!(split("'open").is_err());
        assert!(split("\"open").is_err());
    }

    #[test]
    fn a_pasted_line_runs_on_the_open_mod() {
        let w = clean("overbright-studio-cli props delete --key added:a1 --mod /some/where --json").unwrap();
        assert_eq!(w, ["props", "delete", "--key", "added:a1"]);
        assert_eq!(clean("/opt/x/overbright-studio-cli race delete --race r --mod=/x").unwrap(), ["race", "delete", "--race", "r"]);
        assert!(clean("overbright-studio-cli").is_err());
    }

    #[test]
    fn an_operation_reads_back_as_its_command_or_a_group() {
        let place = json!({"op": "place", "key": {"added": "a1"}, "position": [1.0, 2.0, 3.0], "rotation": [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]]});
        let w = words_of_op(&place);
        assert_eq!(&w[..2], ["props", "move"], "{w:?}");
        assert!(w.contains(&"added:a1".to_string()));
        let l = crate::cli::args::parse(&w).unwrap();
        assert_eq!(crate::cli::ops::request("props.move", &l.args, &MapMod::default(), Path::new("")).unwrap(), place);
        // A point's move names its point as a pair: no flag for that, so the group carries it.
        let mv = json!({"op": "move_point", "race": "r", "point": {"part": "start", "index": 0}, "position": [0.0, 0.0, 0.0]});
        let w = words_of_op(&mv);
        assert_eq!(&w[..2], ["edit", "group"], "{w:?}");
        let l = crate::cli::args::parse(&w).unwrap();
        let back = crate::cli::ops::request("edit.group", &l.args, &MapMod::default(), Path::new("")).unwrap();
        assert_eq!(back["ops"], json!([mv]));
        // A group keeps its label.
        let g = json!({"op": "group", "label": "Two", "ops": [mv.clone(), mv]});
        let w = words_of_op(&g);
        assert_eq!(&w[..2], ["edit", "group"]);
        assert!(w.contains(&"Two".to_string()));
    }
}
