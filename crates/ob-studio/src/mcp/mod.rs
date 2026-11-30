//! Studio's MCP server (`overbright-studio-cli mcp`, docs/modding/studio-cli.md "MCP server"): the command-line
//! tool's commands as tools an agent can call over standard input and output (JSON-RPC, one message per line).
//!
//! The adapter adds no editing of its own. A call is turned into the command line the same command would have
//! (`race_set` with `{"race": "sprint", "laps": 3}` is `race set --race=sprint --laps=3 --json`) and runs through
//! [`crate::cli::run`], so what a tool returns is the command's own JSON document, an edit is checked by the same
//! session as the window's and the command line's, and it is one step of the mod's undo history, named after the
//! agent's program ([`Server::author`]). Around that call the adapter keeps three rules:
//!
//! - **Read-only unless started with `--write`**: without it only the read tools are listed, and a call of a
//!   write tool is refused (`error.kind` `write_disabled`) before anything runs. `--tools` narrows the list
//!   further.
//! - **Only the open mod**: the server is started on one mod (`--mod`), which no argument can change; an argument
//!   that names a file must name one inside it (after links are resolved); a mod inside the game's folder is
//!   refused at the start. The tools that write elsewhere or cannot be undone are not tools ([`tools::exposure`]).
//! - **A journal**: each write call that made a step adds one line to the mod's `.editor/mcp-session.jsonl`
//!   (time, the agent's program, tool, arguments, the step), beside the step's own author in the history.

pub mod schema;
pub mod tools;

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::cli::{self, Env};
use crate::registry::{self, Command, CommandKind};
use tools::Exposure;

/// The server's name in `initialize`.
pub const SERVER_NAME: &str = "overbright-studio";
/// The protocol versions the server speaks, newest first.
pub const PROTOCOLS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];
/// The journal of an agent's write calls, in the mod's editor folder.
pub const JOURNAL: &str = "mcp-session.jsonl";

/// Why a server cannot start.
pub type StartError = String;

/// What the user chose when starting the server.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// The open mod's folder (the one holding `map.obmap`).
    pub mod_dir: PathBuf,
    /// Write tools are available.
    pub write: bool,
    /// When not empty, only these tools (by name) are available.
    pub only: Vec<String>,
}

/// The server's state: one mod, one mode.
pub struct Server {
    env: Env,
    opts: Options,
    /// The mod's folder as the system names it (links resolved), for the path guard.
    root: PathBuf,
    /// The agent's program as it named itself in `initialize`.
    client: String,
}

fn rpc_error(id: &Value, code: i64, message: impl Into<String>) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message.into() } })
}

fn rpc_result(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

/// `path` with `.` and `..` resolved by words, and links resolved for the part that exists.
fn resolved(path: &Path) -> PathBuf {
    let mut done = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::ParentDir => {
                done.pop();
            }
            std::path::Component::CurDir => {}
            other => done.push(other),
        }
    }
    // The longest existing prefix is made real (its links followed); the rest is appended as it is.
    let mut tail = Vec::new();
    let mut head = done.clone();
    loop {
        if let Ok(real) = head.canonicalize() {
            let mut out = real;
            out.extend(tail.iter().rev());
            return out;
        }
        match (head.file_name().map(ToOwned::to_owned), head.parent().map(Path::to_path_buf)) {
            (Some(name), Some(parent)) => {
                tail.push(name);
                head = parent;
            }
            _ => return done,
        }
    }
}

impl Server {
    /// A server on `opts.mod_dir`, reading the game through `env`. The mod must be a folder that is not inside the
    /// game's folder.
    pub fn new(env: Env, opts: Options) -> Result<Server, StartError> {
        let root = opts.mod_dir.canonicalize().map_err(|e| format!("{}: {e}", opts.mod_dir.display()))?;
        if !root.is_dir() {
            return Err(format!("{} is not a folder", root.display()));
        }
        if let Some(game) = env.game.as_ref().and_then(|g| g.canonicalize().ok())
            && root.starts_with(&game)
        {
            return Err(format!("{} is inside the game's folder; a mod lives in the map mods folder", root.display()));
        }
        for t in &opts.only {
            if tools::command_of_tool(t).is_none_or(|c| tools::exposure(c) == Exposure::Never) {
                return Err(format!("--tools: `{t}` is not a tool (see `{} mcp --list`)", cli::PROGRAM));
            }
        }
        Ok(Server { env, opts, root, client: "an agent".into() })
    }

    /// The author of the steps an agent's edits make in the history.
    pub fn author(&self) -> String {
        format!("overbright-studio (MCP, {})", self.client)
    }

    /// The commands that are tools in this server, in the registry's order.
    pub fn available(&self) -> Vec<&'static Command> {
        registry::COMMANDS
            .iter()
            .filter(|c| match tools::exposure(c) {
                Exposure::Read => true,
                Exposure::Write => self.opts.write,
                Exposure::Never => false,
            })
            .filter(|c| self.opts.only.is_empty() || self.opts.only.contains(&tools::tool_name(c)))
            .collect()
    }

    /// Run the protocol over `input` until it ends, one message per line, the answers to `output`.
    pub fn serve(&mut self, input: &mut dyn BufRead, output: &mut dyn Write) -> std::io::Result<()> {
        let mut line = String::new();
        loop {
            line.clear();
            if input.read_line(&mut line)? == 0 {
                return Ok(());
            }
            if line.trim().is_empty() {
                continue;
            }
            if let Some(answer) = self.handle_text(line.trim()) {
                writeln!(output, "{answer}")?;
                output.flush()?;
            }
        }
    }

    /// The answer to one line, none for a notification.
    pub fn handle_text(&mut self, text: &str) -> Option<Value> {
        match serde_json::from_str::<Value>(text) {
            Err(e) => Some(rpc_error(&Value::Null, -32700, format!("not JSON: {e}"))),
            Ok(Value::Array(items)) => {
                let answers: Vec<Value> = items.iter().filter_map(|m| self.handle(m)).collect();
                if answers.is_empty() { None } else { Some(Value::Array(answers)) }
            }
            Ok(m) => self.handle(&m),
        }
    }

    /// The answer to one message, none for a notification.
    pub fn handle(&mut self, msg: &Value) -> Option<Value> {
        let id = msg.get("id").cloned();
        let Some(method) = msg.get("method").and_then(Value::as_str) else {
            // An answer to something the server never asked is ignored; anything else is a bad request.
            return if msg.get("result").is_some() || msg.get("error").is_some() {
                None
            } else {
                Some(rpc_error(&id.unwrap_or(Value::Null), -32600, "not a request"))
            };
        };
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        let Some(id) = id else {
            // A notification (`notifications/initialized`, `notifications/cancelled`): nothing to answer.
            return None;
        };
        Some(match method {
            "initialize" => rpc_result(&id, self.initialize(&params)),
            "ping" => rpc_result(&id, json!({})),
            "tools/list" => rpc_result(&id, json!({ "tools": self.available().iter().map(|c| tools::descriptor(c)).collect::<Vec<_>>() })),
            "tools/call" => match self.call(&params) {
                Ok(r) => rpc_result(&id, r),
                Err(e) => rpc_error(&id, -32602, e),
            },
            "resources/list" => rpc_result(&id, json!({ "resources": resource_list() })),
            "resources/read" => match read_resource(params.get("uri").and_then(Value::as_str).unwrap_or_default()) {
                Ok(r) => rpc_result(&id, r),
                Err(e) => rpc_error(&id, -32002, e),
            },
            other => rpc_error(&id, -32601, format!("unknown method `{other}`")),
        })
    }

    fn initialize(&mut self, params: &Value) -> Value {
        if let Some(n) = params.pointer("/clientInfo/name").and_then(Value::as_str).filter(|n| !n.trim().is_empty()) {
            // The name goes into the history's author field and a line of the journal: no control characters,
            // and short.
            self.client = n.chars().filter(|c| !c.is_control() && *c != '"').take(40).collect();
        }
        self.env.author = self.author();
        let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or_default();
        let version = PROTOCOLS.iter().find(|v| **v == asked).unwrap_or(&PROTOCOLS[0]);
        let mode = if self.opts.write {
            "Write tools are on: each edit is one undo step of the open mod, named after you, and appears in the \
             mod's history. Use dry_run to preview."
        } else {
            "Read-only: only tools that read are listed. The user turns edits on by starting the server with --write."
        };
        json!({
            "protocolVersion": version,
            "capabilities": { "tools": { "listChanged": false }, "resources": { "listChanged": false, "subscribe": false } },
            "serverInfo": { "name": SERVER_NAME, "version": ob_core::build_info::version_line() },
            "instructions": format!(
                "Overbright Studio, on one open mod. {mode} Every tool is a Studio command and returns its JSON \
                 document. The schemas are the resources ob://schema/commands and ob://schema/kinds. Nothing outside \
                 the open mod is read or written by a tool."
            ),
        })
    }

    /// The failure a tool call ends in: a tool result with `isError`, so the agent reads why.
    fn refused(kind: &str, message: String) -> Value {
        let doc = json!({ "format": 1, "ok": false, "error": { "kind": kind, "message": message } });
        json!({ "content": [{ "type": "text", "text": message }], "structuredContent": doc, "isError": true })
    }

    /// A path argument is inside the open mod: relative to it, or absolute, links followed.
    pub fn guard(&self, key: &str, text: &str) -> Result<(), String> {
        let p = Path::new(text);
        let abs = if p.is_absolute() { p.to_path_buf() } else { self.root.join(p) };
        if resolved(&abs).starts_with(&self.root) {
            Ok(())
        } else {
            Err(format!("{key}: `{text}` is outside the open mod; tools work only inside {}", self.root.display()))
        }
    }

    fn call(&mut self, params: &Value) -> Result<Value, String> {
        let name = params.get("name").and_then(Value::as_str).ok_or("tools/call needs a name")?;
        let cmd = tools::command_of_tool(name).ok_or_else(|| format!("unknown tool `{name}`"))?;
        match tools::exposure(cmd) {
            Exposure::Never => {
                return Ok(Self::refused(
                    "not_available",
                    format!("`{name}` is not available over MCP: it writes outside the mod's documents or cannot be undone"),
                ));
            }
            Exposure::Write if !self.opts.write => {
                return Ok(Self::refused(
                    "write_disabled",
                    format!("`{name}` changes the mod and this server is read-only; the user starts it with --write to allow edits"),
                ));
            }
            _ => {}
        }
        if !self.opts.only.is_empty() && !self.opts.only.iter().any(|t| t == name) {
            return Ok(Self::refused("not_available", format!("`{name}` is not among the tools this server was started with")));
        }
        let args = match params.get("arguments") {
            None | Some(Value::Null) => json!({}),
            Some(a) => a.clone(),
        };
        if let Err(e) = schema::validate(&args, &tools::input_schema(cmd), "") {
            return Ok(Self::refused("usage", e));
        }
        let obj = args.as_object().cloned().unwrap_or_default();
        let mut argv: Vec<String> = cmd.name.split('.').map(str::to_string).collect();
        for (k, v) in &obj {
            let text = tools::flag_text(v);
            if tools::PATH_ARGS.contains(&k.as_str())
                && (k != "pack" || text.contains(['/', '\\']) || text.starts_with('.') || text.ends_with(".obpk"))
                && let Err(e) = self.guard(k, &text)
            {
                return Ok(Self::refused("outside_mod", e));
            }
            match k.as_str() {
                "dry_run" => {
                    if v == &Value::Bool(true) {
                        argv.push("--dry-run".into());
                    }
                }
                "region" => argv.push(format!("--region={text}")),
                _ => argv.push(format!("--{k}={text}")),
            }
        }
        argv.push(format!("--mod={}", self.root.display()));
        argv.push("--json".into());
        let (mut out, mut err) = (Vec::new(), Vec::new());
        cli::run(&argv, &self.env, &mut out, &mut err);
        let text = String::from_utf8_lossy(&out).into_owned();
        let doc: Value = serde_json::from_str(&text).unwrap_or_else(|_| {
            json!({ "format": 1, "ok": false, "error": { "kind": "failed", "message": String::from_utf8_lossy(&err) } })
        });
        if cmd.kind == CommandKind::Edit && doc["outcome"] == "made" {
            self.journal(name, &args, &doc);
        }
        let ok = doc["ok"] == true;
        Ok(json!({ "content": [{ "type": "text", "text": text.trim_end() }], "structuredContent": doc, "isError": !ok }))
    }

    /// One line in the mod's journal of agent calls; a failure to write it never undoes the edit.
    fn journal(&self, tool: &str, args: &Value, doc: &Value) {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let entry = json!({
            "format": 1, "time_ms": now, "agent": self.client, "tool": tool, "arguments": args,
            "step": doc["step"], "label": doc["label"], "via": doc["via"],
        });
        let path = self.root.join(ob_map::tools::map::store::EDITOR_DIR).join(JOURNAL);
        let _ = std::fs::create_dir_all(path.parent().unwrap_or(&self.root));
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(f, "{entry}");
        }
    }
}

/// The schema resources.
fn resource_list() -> Value {
    json!([
        { "uri": "ob://schema/studio", "name": "Studio schema", "mimeType": "application/json",
          "description": "The kinds, records and commands of Studio's registries (crates/ob-studio/schema/studio.json)" },
        { "uri": "ob://schema/commands", "name": "Commands", "mimeType": "application/json",
          "description": "Every command with its arguments, types and which are needed" },
        { "uri": "ob://schema/kinds", "name": "Kinds", "mimeType": "application/json",
          "description": "The kinds of content (placement, race) with their fields" },
    ])
}

fn read_resource(uri: &str) -> Result<Value, String> {
    let whole: Value = serde_json::from_str(&registry::export().pretty()).map_err(|e| e.to_string())?;
    let part = match uri {
        "ob://schema/studio" => whole,
        "ob://schema/commands" => whole["commands"].clone(),
        "ob://schema/kinds" => whole["kinds"].clone(),
        other => return Err(format!("no resource `{other}`")),
    };
    let text = serde_json::to_string_pretty(&part).map_err(|e| e.to_string())?;
    Ok(json!({ "contents": [{ "uri": uri, "mimeType": "application/json", "text": text }] }))
}

/// The usage text.
pub const USAGE: &str = "overbright-studio-cli mcp --mod DIR [--write] [--tools a,b] [--game DIR]\n\
Serves Studio's commands as MCP tools on standard input and output, for the one open mod DIR.\n\
  --mod DIR     the mod's folder (the one holding map.obmap); tools work only inside it\n\
  --write       also offer the editing tools (each edit is one undo step); without it only the reading tools\n\
  --tools LIST  offer only these tools (names with underscores, as `mcp --list` prints them)\n\
  --game DIR    the game folder (default: NFSU2_ROOT, else the one the launcher set)\n\
  --list        print the tools this setup would offer and stop\n\
An agent that runs on your computer has your rights: this server limits what its tools do, not what the agent\n\
could do through another route.";

/// `overbright-studio-cli mcp ...`: the exit code. `args` are the words after `mcp`.
pub fn main(args: &[String], mut env: Env, input: &mut dyn BufRead, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let mut opts = Options::default();
    let mut list = false;
    let mut have_mod = false;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        i += 1;
        let (name, inline) = match a.split_once('=') {
            Some((n, v)) if n.starts_with("--") => (n, Some(v.to_string())),
            _ => (a, None),
        };
        let value = |i: &mut usize| -> Option<String> {
            inline.clone().or_else(|| {
                let v = args.get(*i).cloned();
                *i += 1;
                v
            })
        };
        match name {
            "--write" => opts.write = true,
            "--list" => list = true,
            "--help" | "-h" => {
                let _ = writeln!(out, "{USAGE}");
                return cli::OK;
            }
            "--mod" | "--game" | "--tools" => {
                let Some(v) = value(&mut i) else {
                    let _ = writeln!(err, "error: {name} needs a value (see `{} mcp --help`)", cli::PROGRAM);
                    return cli::USAGE;
                };
                match name {
                    "--mod" => {
                        opts.mod_dir = PathBuf::from(v);
                        have_mod = true;
                    }
                    "--game" => env.game = Some(PathBuf::from(v)),
                    _ => opts.only = v.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
                }
            }
            other => {
                let _ = writeln!(err, "error: unknown argument `{other}` (see `{} mcp --help`)", cli::PROGRAM);
                return cli::USAGE;
            }
        }
    }
    if !have_mod {
        let _ = writeln!(err, "error: --mod is needed: the one mod the tools work on (see `{} mcp --help`)", cli::PROGRAM);
        return cli::USAGE;
    }
    let mut server = match Server::new(env, opts) {
        Ok(s) => s,
        Err(e) => {
            let _ = writeln!(err, "error: {e}");
            return cli::FAILED;
        }
    };
    if list {
        for c in server.available() {
            let _ = writeln!(out, "{:<22} {:<6} {}", tools::tool_name(c), c.kind.word(), c.summary);
        }
        return cli::OK;
    }
    match server.serve(input, out) {
        Ok(()) => cli::OK,
        Err(e) => {
            let _ = writeln!(err, "error: {e}");
            cli::FAILED
        }
    }
}
