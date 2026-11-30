//! Studio's MCP server (`overbright-studio-cli mcp`, docs/modding/studio-cli.md "MCP server"): the command-line
//! tool's commands as tools an agent can call over standard input and output (JSON-RPC, one message per line).
//!
//! The adapter adds no editing of its own. A call is turned into the command line the same command would have
//! (`race_set` with `{"race": "sprint", "laps": 3}` is `race set --race=sprint --laps=3 --json`) and runs through
//! [`crate::cli::run`], so what a tool returns is the command's own JSON document, an edit is checked by the same
//! session as the window's and the command line's, and it is one step of the mod's undo history, named after the
//! agent's program ([`Server::author`]). Around that call the adapter keeps three rules:
//!
//! - **Read-only unless started otherwise**: without a flag only the read tools are listed, and a call of an
//!   edit tool is refused (`error.kind` `write_disabled`) before anything runs. With `--suggest` an edit is
//!   checked and kept as a suggestion the user accepts in Studio ([`suggest`]); with `--write` it is made at once.
//!   The user can lower the mode, or stop every call, while the agent runs ([`session::Control`]). `--tools`
//!   narrows the list further.
//! - **Only the open mod**: the server is started on one mod (`--mod`), which no argument can change; an argument
//!   that names a file must name one inside it (after links are resolved); a mod inside the game's folder is
//!   refused at the start. The tools that write elsewhere or cannot be undone are not tools ([`tools::exposure`]).
//! - **A journal**: each call adds one line to the mod's `.editor/mcp-session.jsonl` (time, the agent's program,
//!   tool, arguments, what came of it, the step), beside the step's own author in the history; Studio's Agents
//!   page shows it ([`session`]).

pub mod connect;
pub mod schema;
pub mod session;
pub mod suggest;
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
/// The journal of an agent's calls, in the mod's editor folder.
pub const JOURNAL: &str = session::JOURNAL;

/// What an agent may do, least first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mode {
    /// Only the tools that read.
    #[default]
    ReadOnly,
    /// Edits are checked and kept as suggestions the user accepts.
    Suggest,
    /// Edits are made, each one undo step.
    Write,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::ReadOnly, Mode::Suggest, Mode::Write];

    /// Its word in the control file and the flags' help.
    pub fn word(self) -> &'static str {
        match self {
            Mode::ReadOnly => "read-only",
            Mode::Suggest => "suggest",
            Mode::Write => "write",
        }
    }

    pub fn from_word(w: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.word() == w)
    }
}

/// Why a server cannot start.
pub type StartError = String;

/// What the user chose when starting the server.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// The open mod's folder (the one holding `map.obmap`).
    pub mod_dir: PathBuf,
    /// What the agent may do.
    pub mode: Mode,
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
    /// This connection's id in the journal.
    session: String,
    /// The mod's editor folder: the journal, the control file and the suggestions.
    edir: PathBuf,
}

fn rpc_error(id: &Value, code: i64, message: impl Into<String>) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message.into() } })
}

fn rpc_result(id: &Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

/// Whether `text` (a path, relative to `root` or absolute) is inside `root`, links followed.
pub fn inside(root: &Path, text: &str) -> bool {
    let p = Path::new(text);
    let abs = if p.is_absolute() { p.to_path_buf() } else { root.join(p) };
    resolved(&abs).starts_with(resolved(root))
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
        let session = format!("{:x}-{}", session::now_ms(), std::process::id());
        let edir = root.join(ob_map::tools::map::store::EDITOR_DIR);
        Ok(Server { env, opts, root, client: "an agent".into(), session, edir })
    }

    /// The author of the steps an agent's edits make in the history.
    pub fn author(&self) -> String {
        format!("overbright-studio (MCP, {})", self.client)
    }

    /// The commands that are tools in this server, in the registry's order.
    pub fn available(&self) -> Vec<&'static Command> {
        let mode = self.mode_now();
        registry::COMMANDS
            .iter()
            .filter(|c| match tools::exposure(c) {
                Exposure::Read => true,
                Exposure::Write => mode >= Mode::Suggest,
                Exposure::Never => false,
            })
            .filter(|c| self.opts.only.is_empty() || self.opts.only.contains(&tools::tool_name(c)))
            .collect()
    }

    /// What the agent may do now: what the server was started with, lowered by the user's control file.
    pub fn mode_now(&self) -> Mode {
        session::read_control(&self.edir).mode().map_or(self.opts.mode, |m| m.min(self.opts.mode))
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
        *self.env.author.borrow_mut() = self.author();
        let mut start = session::Entry::new("session", &self.session, &self.client);
        start.mode = self.opts.mode.word().into();
        session::append(&self.edir, &start);
        let asked = params.get("protocolVersion").and_then(Value::as_str).unwrap_or_default();
        let version = PROTOCOLS.iter().find(|v| **v == asked).unwrap_or(&PROTOCOLS[0]);
        let mode = match self.opts.mode {
            Mode::Write => {
                "Write tools are on: each edit is one undo step of the open mod, named after you, and appears in \
                 the mod's history. Use dry_run to preview."
            }
            Mode::Suggest => {
                "Edits are suggestions: a tool call checks the edit and the user accepts it in Studio; it is not \
                 made until then. Use dry_run to preview."
            }
            Mode::ReadOnly => {
                "Read-only: only tools that read are listed. The user turns edits on by starting the server with \
                 --suggest or --write."
            }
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
        let args = match params.get("arguments") {
            None | Some(Value::Null) => json!({}),
            Some(a) => a.clone(),
        };
        let result = self.run_tool(name, cmd, &args);
        self.journal(name, &args, &result);
        Ok(result)
    }

    fn run_tool(&mut self, name: &str, cmd: &'static Command, args: &Value) -> Value {
        let control = session::read_control(&self.edir);
        if control.stopped {
            return Self::refused(
                "stopped",
                "the user stopped agents in Studio; no tool works until they let agents work again".into(),
            );
        }
        let mode = control.mode().map_or(self.opts.mode, |m| m.min(self.opts.mode));
        match tools::exposure(cmd) {
            Exposure::Never => {
                return Self::refused(
                    "not_available",
                    format!("`{name}` is not available over MCP: it writes outside the mod's documents, cannot be undone or is the user's to decide"),
                );
            }
            Exposure::Write if mode == Mode::ReadOnly => {
                let why = if self.opts.mode == Mode::ReadOnly {
                    "this server is read-only; the user starts it with --suggest or --write to allow edits"
                } else {
                    "the user has limited agents to reading in Studio"
                };
                return Self::refused("write_disabled", format!("`{name}` changes the mod and {why}"));
            }
            _ => {}
        }
        if !self.opts.only.is_empty() && !self.opts.only.iter().any(|t| t == name) {
            return Self::refused("not_available", format!("`{name}` is not among the tools this server was started with"));
        }
        if let Err(e) = schema::validate(args, &tools::input_schema(cmd), "") {
            return Self::refused("usage", e);
        }
        let obj = args.as_object().cloned().unwrap_or_default();
        for (k, v) in &obj {
            let text = tools::flag_text(v);
            if tools::PATH_ARGS.contains(&k.as_str())
                && (k != "pack" || text.contains(['/', '\\']) || text.starts_with('.') || text.ends_with(".obpk"))
                && let Err(e) = self.guard(k, &text)
            {
                return Self::refused("outside_mod", e);
            }
        }
        // A reading tool that can also write its answer to a file (`--to`) does not, in a read-only server.
        if mode == Mode::ReadOnly && obj.contains_key("to") {
            return Self::refused("write_disabled", format!("`{name}` would write a file (`to`) and this server only reads"));
        }
        let mut argv = argv_for(cmd, &obj, &self.root);
        // An edit while the agent only suggests is checked as a dry run and kept, not made.
        let suggesting = cmd.kind == CommandKind::Edit && mode == Mode::Suggest && !argv.contains(&"--dry-run".to_string());
        if suggesting {
            argv.push("--dry-run".into());
        }
        let (mut out, mut err) = (Vec::new(), Vec::new());
        cli::run(&argv, &self.env, &mut out, &mut err);
        let mut doc: Value = serde_json::from_slice(&out).unwrap_or_else(|_| {
            json!({ "format": 1, "ok": false, "error": { "kind": "failed", "message": String::from_utf8_lossy(&err) } })
        });
        if suggesting && doc["ok"] == true && doc["outcome"] == "dry_run" {
            match suggest::make(&self.edir, &self.session, &self.client, &self.author(), name, args, &doc) {
                Ok(s) => {
                    doc["outcome"] = json!("suggested");
                    doc["suggestion"] = json!(s.id);
                    doc["message"] = json!("Kept as a suggestion: the edit is made when the user accepts it in Studio.");
                }
                Err(e) => return Self::refused("failed", format!("the suggestion was not kept: {e}")),
            }
        }
        let text = serde_json::to_string_pretty(&doc).unwrap_or_default();
        let ok = doc["ok"] == true;
        json!({ "content": [{ "type": "text", "text": text }], "structuredContent": doc, "isError": !ok })
    }

    /// One line in the mod's journal for a call; a failure to write it never undoes the edit.
    fn journal(&self, tool: &str, args: &Value, result: &Value) {
        let doc = &result["structuredContent"];
        let mut e = session::Entry::new("call", &self.session, &self.client);
        e.tool = tool.into();
        e.arguments = args.clone();
        e.ok = result["isError"] == false;
        e.outcome = doc["outcome"].as_str().unwrap_or(if e.ok { "ok" } else { "refused" }).into();
        e.result = if e.ok {
            doc["message"].as_str().or(doc["label"].as_str()).unwrap_or(&e.outcome).to_string()
        } else {
            doc["error"]["message"].as_str().unwrap_or("failed").to_string()
        };
        e.result = e.result.chars().take(200).collect();
        e.step = doc["step"].as_u64();
        e.label = doc["label"].as_str().unwrap_or_default().into();
        e.suggestion = doc["suggestion"].as_str().unwrap_or_default().into();
        session::append(&self.edir, &e);
    }
}

/// The command line a tool call is: the command's words, one `--flag=value` per argument, the open mod and `--json`.
pub(crate) fn argv_for(cmd: &Command, obj: &serde_json::Map<String, Value>, root: &Path) -> Vec<String> {
    let mut argv: Vec<String> = cmd.name.split('.').map(str::to_string).collect();
    for (k, v) in obj {
        match k.as_str() {
            "dry_run" => {
                if v == &Value::Bool(true) {
                    argv.push("--dry-run".into());
                }
            }
            _ => argv.push(format!("--{k}={}", tools::flag_text(v))),
        }
    }
    argv.push(format!("--mod={}", root.display()));
    argv.push("--json".into());
    argv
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
pub const USAGE: &str = "overbright-studio-cli mcp --mod DIR [--suggest | --write] [--tools a,b] [--game DIR]\n\
Serves Studio's commands as MCP tools on standard input and output, for the one open mod DIR.\n\
  --mod DIR     the mod's folder (the one holding map.obmap); tools work only inside it\n\
  --suggest     also offer the editing tools, but an edit is only kept as a suggestion you accept in Studio\n\
  --write       also offer the editing tools, made at once (each edit is one undo step); without either only the reading tools\n\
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
            "--write" => opts.mode = Mode::Write,
            "--suggest" => opts.mode = opts.mode.max(Mode::Suggest),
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
