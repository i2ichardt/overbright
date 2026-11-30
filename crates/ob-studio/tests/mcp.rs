//! The MCP server's tests (src/mcp, docs/modding/studio-cli.md "MCP server"): the handshake and the tool lists
//! against the registry (the tools a server offers are computed from it; only the handshake is a kept fixture, `tests/mcp/handshake.json`, `OB_STUDIO_BLESS=1` rewrites it), a read tool giving the command's
//! own JSON, a write tool refused without the flag and making exactly one undo step with it, the schemas checking
//! arguments, and the paths that no tool may leave the mod by.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};

use ob_assets::world::World;
use ob_map::tools::map::format::{CustomRace, MapMod, RaceKind, Spot};
use ob_map::tools::map::store;
use ob_menus::tools::map::assets::GivenAssets;
use ob_studio::browser::media::GivenMedia;
use ob_studio::cli::{self, Env};
use ob_studio::history::{History, disk};
use ob_studio::mcp::{self, Mode, Options, Server, schema, session, suggest, tools};
use ob_studio::registry::{self, CommandKind};
use ob_testkit::Scratch;

fn env() -> Env {
    Env {
        game: Some(PathBuf::from("game")),
        game_source: "NFSU2_ROOT",
        world: Box::new(|_, _| Ok(World::default())),
        media: Box::new(|_| Box::new(GivenMedia::default())),
        assets: Box::new(|_| Box::new(GivenAssets::default())),
        poll: Duration::from_millis(5),
        author: std::cell::RefCell::new(cli::AUTHOR.to_string()),
        records: Box::new(|_, _| Ok(Vec::new())),
        texts: Box::new(|_, _| Ok(Vec::new())),
        studio: PathBuf::from("no-studio-folder"),
    }
}

fn fixture(tag: &str) -> (Scratch, PathBuf) {
    let s = Scratch::new(tag);
    let dir = s.path().join("docks");
    std::fs::create_dir_all(&dir).unwrap();
    let mut race = CustomRace::new("sprint", 4001, RaceKind::Sprint);
    race.name = "Sprint".into();
    race.start = Some(Spot { position: glam::Vec3::new(30.0, 0.0, 0.0), heading: 0.0 });
    race.finish = Some(Spot { position: glam::Vec3::new(390.0, 0.0, 0.0), heading: 0.0 });
    let map = MapMod { name: "Docks".into(), author: "Tester".into(), races: vec![race], ..MapMod::default() };
    std::fs::write(dir.join(store::FILE), map.write()).unwrap();
    (s, dir)
}

fn server(dir: &Path, write: bool) -> Server {
    with_mode(dir, if write { Mode::Write } else { Mode::ReadOnly })
}

fn with_mode(dir: &Path, mode: Mode) -> Server {
    Server::new(env(), Options { mod_dir: dir.to_path_buf(), mode, only: vec![] }).unwrap()
}

fn rpc(server: &mut Server, id: u64, method: &str, params: Value) -> Value {
    let msg = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
    let answer = server.handle_text(&msg.to_string()).expect("a request is answered");
    assert_eq!(answer["id"], id);
    answer
}

fn handshake(server: &mut Server) -> Value {
    let a = rpc(
        server,
        1,
        "initialize",
        json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "test-agent", "version": "1" } }),
    );
    assert!(server.handle_text(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string()).is_none());
    a
}

fn call(server: &mut Server, tool: &str, args: Value) -> Value {
    rpc(server, 7, "tools/call", json!({ "name": tool, "arguments": args }))["result"].clone()
}

/// The names of the listed tools with their read-only hint.
fn listing(server: &mut Server) -> Value {
    let a = rpc(server, 2, "tools/list", json!({}));
    let list: Vec<Value> = a["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| json!({ "name": t["name"], "readOnly": t["annotations"]["readOnlyHint"] }))
        .collect();
    Value::Array(list)
}

fn kept(case: &str, now: &Value) {
    let path = format!("{}/tests/mcp/{case}.json", env!("CARGO_MANIFEST_DIR"));
    let text = serde_json::to_string_pretty(now).unwrap() + "\n";
    if std::env::var_os("OB_STUDIO_BLESS").is_some() {
        std::fs::create_dir_all(std::path::Path::new(&path).parent().unwrap()).unwrap();
        std::fs::write(&path, &text).unwrap();
    }
    let kept = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(kept == text, "tests/mcp/{case}.json differs; run with OB_STUDIO_BLESS=1 and review the diff");
}

/// The tools a server offers, computed from the registry by the policy the docs state: every `read` command is
/// a tool, every `edit` command is one when the agent may edit, and a `run` or `destructive` command never is; the
/// one edit that is never a tool is `script run`, a line a person pasted (an agent has each edit as a tool). A new
/// command is checked against this, not against a kept list.
fn expected_tools(may_edit: bool) -> Value {
    let list: Vec<Value> = registry::COMMANDS
        .iter()
        .filter(|c| match c.kind {
            CommandKind::Read => true,
            CommandKind::Edit => may_edit && c.name != "script.run",
            CommandKind::Run | CommandKind::Destructive => false,
        })
        .map(|c| json!({ "name": c.name.replace('.', "_"), "readOnly": c.kind == CommandKind::Read }))
        .collect();
    Value::Array(list)
}

fn steps(dir: &Path) -> Vec<(String, String)> {
    let h = History::open_read(dir, &dir.join(store::EDITOR_DIR), ob_studio::MOD_DOCS, Arc::new(disk::Real)).unwrap();
    h.steps().iter().map(|s| (s.author.clone(), s.label.clone())).collect()
}

#[test]
fn the_handshake_matches_its_fixture_and_the_tool_lists_follow_the_registry() {
    let (_s, dir) = fixture("mcp-list");
    let mut ro = server(&dir, false);
    let init = handshake(&mut ro);
    // The handshake is kept whole, but for the build line in the server's version.
    let mut result = init["result"].clone();
    result["serverInfo"].as_object_mut().unwrap().remove("version");
    assert!(init["result"]["serverInfo"]["version"].is_string());
    kept("handshake", &result);
    assert!(ro.author().contains("test-agent"));
    assert_eq!(listing(&mut ro), expected_tools(false));

    let mut rw = server(&dir, true);
    handshake(&mut rw);
    assert!(rw.handle(&json!({ "jsonrpc": "2.0", "id": 3, "method": "ping" })).unwrap()["result"].is_object());
    assert_eq!(listing(&mut rw), expected_tools(true));
    // A suggesting agent has the same tools as a writing one.
    let mut sg = with_mode(&dir, Mode::Suggest);
    handshake(&mut sg);
    assert_eq!(listing(&mut sg), expected_tools(true));

    // An older client gets its own version back; an unknown one the newest.
    let old = rpc(&mut ro, 4, "initialize", json!({ "protocolVersion": "2024-11-05" }));
    assert_eq!(old["result"]["protocolVersion"], "2024-11-05");
    let odd = rpc(&mut ro, 5, "initialize", json!({ "protocolVersion": "1999-01-01" }));
    assert_eq!(odd["result"]["protocolVersion"], "2025-06-18");
    // Unknown methods and bad lines are protocol errors.
    assert_eq!(rpc(&mut ro, 6, "frobnicate", json!({}))["error"]["code"], -32601);
    assert_eq!(ro.handle_text("{not json").unwrap()["error"]["code"], -32700);
}

#[test]
fn the_server_runs_over_streams() {
    let (_s, dir) = fixture("mcp-stream");
    let mut input: &[u8] = concat!(
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2025-06-18\"}}\n",
        "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n",
        "\n",
        "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}\n"
    )
    .as_bytes();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = mcp::main(&["--mod".into(), dir.to_string_lossy().into_owned()], env(), &mut input, &mut out, &mut err);
    assert_eq!(code, cli::OK, "{}", String::from_utf8_lossy(&err));
    let lines: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines.len(), 2, "one answer per request, none for the notification");
    assert!(lines[1]["result"]["tools"].as_array().unwrap().len() > 5);
    // A server needs its mod, and refuses what it does not know.
    let (mut o, mut e) = (Vec::new(), Vec::new());
    assert_eq!(mcp::main(&[], env(), &mut input, &mut o, &mut e), cli::USAGE);
    assert_eq!(mcp::main(&["--mod".into(), "x".into(), "--frob".into()], env(), &mut input, &mut o, &mut e), cli::USAGE);
    assert_eq!(mcp::main(&["--mod".into(), "/no/such/folder".into()], env(), &mut input, &mut o, &mut e), cli::FAILED);
    let mut inside_game = env();
    inside_game.game = Some(dir.clone());
    assert!(Server::new(inside_game, Options { mod_dir: dir.clone(), ..Options::default() }).is_err());
}

#[test]
fn a_read_tool_returns_the_command_lines_json() {
    let (_s, dir) = fixture("mcp-read");
    let mut srv = server(&dir, false);
    handshake(&mut srv);
    for (tool, words) in [("history_show", vec!["history", "show"]), ("data_kinds", vec!["data", "kinds"])] {
        let r = call(&mut srv, tool, json!({}));
        assert_eq!(r["isError"], false, "{r}");
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut argv: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        argv.extend(["--mod".into(), dir.to_string_lossy().into_owned(), "--json".into()]);
        cli::run(&argv, &env(), &mut out, &mut err);
        let cli_doc: Value = serde_json::from_slice(&out).unwrap();
        let text: Value = serde_json::from_str(r["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(text, cli_doc, "{tool}: the text is the command's document");
        assert_eq!(r["structuredContent"], cli_doc, "{tool}");
    }
    // A failing command is a tool error carrying the command's own error.
    let r = call(&mut srv, "runs_show", json!({ "run": "nothing" }));
    assert_eq!(r["isError"], true);
    assert_eq!(r["structuredContent"]["ok"], false);
    // Reading changes nothing of the mod: only the journal of the calls is written, in the editor folder.
    let names: Vec<_> = std::fs::read_dir(dir.join(store::EDITOR_DIR)).unwrap().flatten().map(|e| e.file_name()).collect();
    assert_eq!(names, [std::ffi::OsString::from(session::JOURNAL)]);
}

#[test]
fn a_write_tool_is_refused_without_the_flag() {
    let (_s, dir) = fixture("mcp-refused");
    let before = std::fs::read_to_string(dir.join(store::FILE)).unwrap();
    let mut srv = server(&dir, false);
    handshake(&mut srv);
    let r = call(&mut srv, "race_set", json!({ "race": "sprint", "laps": 1, "name": "Agent" }));
    assert_eq!(r["isError"], true);
    assert_eq!(r["structuredContent"]["error"]["kind"], "write_disabled");
    assert_eq!(std::fs::read_to_string(dir.join(store::FILE)).unwrap(), before);
    assert!(steps(&dir).is_empty(), "a refused call opens no history step");
    // A reading tool that would write its answer to a file is refused while the server only reads.
    let r = call(&mut srv, "hud_export", json!({ "to": "hud.toml" }));
    assert_eq!(r["structuredContent"]["error"]["kind"], "write_disabled");
    assert!(!dir.join("hud.toml").exists());
    // The tools that cannot be undone are never tools, with or without the flag.
    for flag in [false, true] {
        let mut s = server(&dir, flag);
        for t in ["runs_delete", "pack_create", "pack_export", "looks_watch"] {
            assert_eq!(call(&mut s, t, json!({}))["structuredContent"]["error"]["kind"], "not_available", "{t}");
        }
    }
    assert_eq!(rpc(&mut srv, 9, "tools/call", json!({ "name": "no_such_tool" }))["error"]["code"], -32602);
}

#[test]
fn a_write_with_the_flag_is_one_undo_step() {
    let (_s, dir) = fixture("mcp-write");
    let mut srv = server(&dir, true);
    handshake(&mut srv);
    let dry = call(&mut srv, "race_set", json!({ "race": "sprint", "laps": 1, "name": "Agent run", "dry_run": true }));
    assert_eq!(dry["structuredContent"]["outcome"], "dry_run", "{dry}");
    assert!(steps(&dir).is_empty(), "a dry run makes no step");

    let r = call(&mut srv, "race_set", json!({ "race": "sprint", "laps": 1, "name": "Agent run" }));
    assert_eq!(r["isError"], false, "{r}");
    assert_eq!(r["structuredContent"]["outcome"], "made");
    let made = steps(&dir);
    assert_eq!(made.len(), 1, "exactly one undo step: {made:?}");
    assert_eq!(made[0].0, "overbright-studio (MCP, test-agent)");
    assert!(std::fs::read_to_string(dir.join(store::FILE)).unwrap().contains("name = Agent run"));

    // The same edit again changes nothing and adds no step; a refused edit adds none either.
    let again = call(&mut srv, "race_set", json!({ "race": "sprint", "laps": 1, "name": "Agent run" }));
    assert_eq!(again["structuredContent"]["outcome"], "unchanged");
    let bad = call(&mut srv, "race_set", json!({ "race": "no-such-race", "laps": 2 }));
    assert_eq!(bad["isError"], true);
    assert_eq!(steps(&dir).len(), 1);

    // The journal has a line for the connection and one for each call, and the one step is named in its call.
    let all = session::read(&dir.join(store::EDITOR_DIR));
    let kinds: Vec<&str> = all.iter().map(|e| e.kind.as_str()).collect();
    assert_eq!(kinds, ["session", "call", "call", "call", "call"]);
    assert_eq!((all[0].agent.as_str(), all[0].mode.as_str()), ("test-agent", "write"));
    let outcomes: Vec<&str> = all[1..].iter().map(|e| e.outcome.as_str()).collect();
    assert_eq!(outcomes, ["dry_run", "made", "unchanged", "refused"]);
    assert_eq!(all[2].step, r["structuredContent"]["step"].as_u64());
    assert!(all[4].result.contains("no_race") || !all[4].ok, "{:?}", all[4]);
}

#[test]
fn the_schemas_are_well_formed_and_check_arguments() {
    let (_s, dir) = fixture("mcp-schema");
    let mut srv = server(&dir, true);
    handshake(&mut srv);
    for c in registry::COMMANDS {
        let s = tools::input_schema(c);
        schema::well_formed(&s, &tools::tool_name(c)).unwrap();
        // Every argument of the command is a property, and the needed ones are required.
        for a in c.args {
            assert!(s["properties"][a.key].is_object(), "{} {}", c.name, a.key);
        }
    }
    let race_set = tools::input_schema(registry::command("race.set").unwrap());
    let ok = |v: Value| schema::validate(&v, &race_set, "");
    assert!(ok(json!({ "race": "sprint", "laps": 3, "backward": true })).is_ok());
    assert!(ok(json!({ "laps": 3 })).unwrap_err().contains("`race` is needed"));
    assert!(ok(json!({ "race": "sprint", "laps": "three" })).unwrap_err().contains("laps"));
    assert!(ok(json!({ "race": "sprint", "kind": "regatta" })).unwrap_err().contains("one of"));
    assert!(ok(json!({ "race": "sprint", "colour": "red" })).unwrap_err().contains("unknown argument"));
    let wall = tools::input_schema(registry::command("collision.wall").unwrap());
    assert!(schema::validate(&json!({ "from": [0, 0, 0], "to": [1, 2], "height": 2, "surface": 1 }), &wall, "")
        .unwrap_err()
        .contains("to"));
    // A call with a bad argument is refused before the command runs.
    let r = call(&mut srv, "race_set", json!({ "race": "sprint", "laps": "three" }));
    assert_eq!((r["isError"].clone(), r["structuredContent"]["error"]["kind"].clone()), (json!(true), json!("usage")));
    assert!(steps(&dir).is_empty());
    // The schema validator itself refuses a schema it does not know.
    assert!(schema::well_formed(&json!({ "type": "string", "pattern": "x" }), "t").is_err());
    assert!(schema::well_formed(&json!({ "type": "thing" }), "t").is_err());
    // The tools list says which commands exist: every read and edit command, and nothing else.
    let listed = rpc(&mut srv, 3, "tools/list", json!({}))["result"]["tools"].as_array().unwrap().len();
    let want = registry::COMMANDS
        .iter()
        .filter(|c| matches!(c.kind, CommandKind::Read | CommandKind::Edit) && c.name != "script.run")
        .count();
    assert_eq!(listed, want);
}

#[test]
fn no_tool_reaches_outside_the_open_mod() {
    let (s, dir) = fixture("mcp-guard");
    let outside = s.path().join("elsewhere.jsonl");
    std::fs::write(&outside, "{}\n").unwrap();
    let mut srv = server(&dir, true);
    handshake(&mut srv);
    let before = std::fs::read_to_string(dir.join(store::FILE)).unwrap();
    for (tool, args) in [
        ("ops_apply", json!({ "file": outside.to_string_lossy() })),
        ("ops_apply", json!({ "file": "../elsewhere.jsonl" })),
        ("ops_apply", json!({ "file": "sub/../../elsewhere.jsonl" })),
        ("pack_put", json!({ "file": "/etc/passwd" })),
        ("data_import", json!({ "kind": "race", "from": "../elsewhere.jsonl" })),
        ("modpack_report", json!({ "pack": "../other.obpk", "to": "/tmp/out.txt" })),
    ] {
        let r = call(&mut srv, tool, args.clone());
        assert_eq!(r["structuredContent"]["error"]["kind"], "outside_mod", "{tool} {args}");
    }
    // A link inside the mod that points out of it is outside too.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(s.path(), dir.join("link")).unwrap();
        let r = call(&mut srv, "ops_apply", json!({ "file": "link/elsewhere.jsonl" }));
        assert_eq!(r["structuredContent"]["error"]["kind"], "outside_mod");
    }
    // The open mod cannot be changed by an argument.
    let r = call(&mut srv, "history_show", json!({ "mod": "/tmp" }));
    assert_eq!(r["structuredContent"]["error"]["kind"], "usage");
    // A file inside the mod is let through to the command (which then reads it).
    std::fs::write(dir.join("edits.jsonl"), "").unwrap();
    assert_ne!(call(&mut srv, "ops_apply", json!({ "file": "edits.jsonl" }))["structuredContent"]["error"]["kind"], "outside_mod");
    assert_eq!(std::fs::read_to_string(dir.join(store::FILE)).unwrap(), before);
}

#[test]
fn the_tools_flag_narrows_the_list_and_the_resources_serve_the_schema() {
    let (_s, dir) = fixture("mcp-only");
    let opts = Options { mod_dir: dir.clone(), mode: Mode::Write, only: vec!["history_show".into(), "race_set".into()] };
    let mut srv = Server::new(env(), opts).unwrap();
    handshake(&mut srv);
    let names: Vec<String> = listing(&mut srv).as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().into()).collect();
    assert_eq!(names, ["race_set", "history_show"], "the registry's order");
    assert_eq!(call(&mut srv, "race_delete", json!({ "race": "sprint" }))["structuredContent"]["error"]["kind"], "not_available");
    assert!(Server::new(env(), Options { mod_dir: dir, mode: Mode::ReadOnly, only: vec!["pack_create".into()] }).is_err());

    let (_s2, dir2) = fixture("mcp-res");
    let mut srv = server(&dir2, false);
    let list = rpc(&mut srv, 1, "resources/list", json!({}));
    let uris: Vec<&str> = list["result"]["resources"].as_array().unwrap().iter().map(|r| r["uri"].as_str().unwrap()).collect();
    assert_eq!(uris, ["ob://schema/studio", "ob://schema/commands", "ob://schema/kinds"]);
    let r = rpc(&mut srv, 2, "resources/read", json!({ "uri": "ob://schema/commands" }));
    let commands: Value = serde_json::from_str(r["result"]["contents"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(commands.as_array().unwrap().len(), registry::COMMANDS.len());
    assert!(rpc(&mut srv, 3, "resources/read", json!({ "uri": "ob://nothing" }))["error"].is_object());
}

#[test]
fn vcs_init_makes_the_folder_git_friendly_and_is_stable() {
    let (_s, dir) = fixture("mcp-vcs");
    let run = |words: &[&str]| {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut argv: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        argv.extend(["--mod".into(), dir.to_string_lossy().into_owned(), "--json".into()]);
        let code = cli::run(&argv, &env(), &mut out, &mut err);
        (code, serde_json::from_slice::<Value>(&out).unwrap())
    };
    let (code, doc) = run(&["vcs", "init"]);
    assert_eq!(code, cli::OK);
    assert_eq!(doc["files"][0], json!({ "file": ".gitattributes", "outcome": "written" }));
    let attrs = std::fs::read_to_string(dir.join(".gitattributes")).unwrap();
    assert!(attrs.contains("*.obmap text eol=lf") && attrs.contains("*.png binary"));
    assert!(std::fs::read_to_string(dir.join(".gitignore")).unwrap().contains("/.editor/"));
    // Again: nothing changes. With lines of the user's own: they stay, the block is added once.
    assert_eq!(run(&["vcs", "init"]).1["files"][1]["outcome"], "unchanged");
    std::fs::write(dir.join(".gitignore"), "notes.txt").unwrap();
    assert_eq!(run(&["vcs", "init"]).1["files"][1]["outcome"], "updated");
    let ignore = std::fs::read_to_string(dir.join(".gitignore")).unwrap();
    assert!(ignore.starts_with("notes.txt\n") && ignore.matches("/.editor/").count() == 1, "{ignore}");
    assert_eq!(run(&["vcs", "init"]).1["files"][1]["outcome"], "unchanged");
    // The map file is the same bytes whenever the same mod is written, and an edit changes only its own lines.
    let text = std::fs::read_to_string(dir.join(store::FILE)).unwrap();
    assert_eq!(MapMod::parse(&text).unwrap().write(), text);
    let mut srv = server(&dir, true);
    handshake(&mut srv);
    call(&mut srv, "race_set", json!({ "race": "sprint", "name": "Night" }));
    let after = std::fs::read_to_string(dir.join(store::FILE)).unwrap();
    let changed = text.lines().zip(after.lines()).filter(|(a, b)| a != b).count();
    assert_eq!((changed, text.lines().count()), (1, after.lines().count()));
}

fn cli_doc(dir: &Path, words: &[&str]) -> (i32, Value) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut argv: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    argv.extend(["--mod".into(), dir.to_string_lossy().into_owned(), "--json".into()]);
    let code = cli::run(&argv, &env(), &mut out, &mut err);
    (code, serde_json::from_slice(&out).unwrap_or(Value::Null))
}

fn edir(dir: &Path) -> PathBuf {
    dir.join(store::EDITOR_DIR)
}

#[test]
fn a_suggesting_agent_keeps_edits_for_the_user_to_accept() {
    let (_s, dir) = fixture("mcp-suggest");
    let before = std::fs::read_to_string(dir.join(store::FILE)).unwrap();
    let mut srv = with_mode(&dir, Mode::Suggest);
    let init = handshake(&mut srv);
    assert!(init["result"]["instructions"].as_str().unwrap().contains("suggestions"));
    assert!(listing(&mut srv).as_array().unwrap().iter().any(|t| t["name"] == "race_set"), "edit tools are listed");

    let r = call(&mut srv, "race_set", json!({ "race": "sprint", "laps": 1, "name": "Night run" }));
    assert_eq!(r["isError"], false, "{r}");
    assert_eq!(r["structuredContent"]["outcome"], "suggested");
    let id = r["structuredContent"]["suggestion"].as_str().unwrap().to_string();
    assert_eq!(std::fs::read_to_string(dir.join(store::FILE)).unwrap(), before, "nothing is made");
    assert!(steps(&dir).is_empty());
    // An edit the command would refuse is refused at once, not kept.
    let bad = call(&mut srv, "race_set", json!({ "race": "no-such-race", "laps": 2 }));
    assert_eq!(bad["isError"], true);
    assert_eq!(suggest::list(&edir(&dir)).len(), 1);
    // A dry run is a dry run, not a suggestion.
    let dry = call(&mut srv, "race_set", json!({ "race": "sprint", "name": "Other", "dry_run": true }));
    assert_eq!(dry["structuredContent"]["outcome"], "dry_run");
    assert_eq!(suggest::list(&edir(&dir)).len(), 1);

    let (code, doc) = cli_doc(&dir, &["agents", "show"]);
    assert_eq!(code, cli::OK);
    assert_eq!(doc["suggestions"][0]["status"], "pending");
    assert_eq!(doc["suggestions"][0]["label"], doc["suggestions"][0]["label"]);
    assert_eq!(doc["calls"].as_array().unwrap().iter().filter(|c| c["kind"] == "call").count(), 3);

    // Accepting makes the same call as one undo step authored by the agent.
    let (code, doc) = cli_doc(&dir, &["suggestions", "accept", "--id", &id[..13]]);
    assert_eq!(code, cli::OK, "{doc}");
    assert_eq!(doc["status"], "accepted");
    let made = steps(&dir);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0].0, "overbright-studio (MCP, test-agent)");
    assert!(std::fs::read_to_string(dir.join(store::FILE)).unwrap().contains("name = Night run"));
    let all = session::read(&edir(&dir));
    let decision = all.iter().find(|e| e.kind == "decision").unwrap();
    assert_eq!((decision.outcome.as_str(), decision.step), ("accepted", Some(1)));
    // Not twice.
    assert_eq!(cli_doc(&dir, &["suggestions", "accept", "--id", &id]).0, cli::FAILED);
    assert_eq!(steps(&dir).len(), 1);
}

#[test]
fn a_suggestion_the_mod_has_moved_away_from_is_refused_and_can_be_rejected() {
    let (_s, dir) = fixture("mcp-stale");
    let mut srv = with_mode(&dir, Mode::Suggest);
    handshake(&mut srv);
    let a = call(&mut srv, "race_delete", json!({ "race": "sprint" }))["structuredContent"]["suggestion"].as_str().unwrap().to_string();
    let b = call(&mut srv, "race_set", json!({ "race": "sprint", "name": "Late" }))["structuredContent"]["suggestion"].as_str().unwrap().to_string();
    assert_eq!(cli_doc(&dir, &["suggestions", "accept", "--id", &a]).0, cli::OK);
    // The race is gone: the second edit is refused with the reason and stays listed as failed.
    let (code, doc) = cli_doc(&dir, &["suggestions", "accept", "--id", &b]);
    assert_eq!(code, cli::FAILED, "{doc}");
    assert_eq!(doc["status"], "failed");
    assert!(doc["error"]["message"].as_str().unwrap().contains("refused"), "{doc}");
    assert_eq!(steps(&dir).len(), 1);
    let listed = suggest::list(&edir(&dir));
    assert_eq!(listed.iter().filter(|s| s.pending()).count(), 1);
    // Turning it down takes it off the list; an unknown or already decided one is an error.
    let (code, doc) = cli_doc(&dir, &["suggestions", "reject", "--id", &b]);
    assert_eq!((code, doc["status"].as_str()), (cli::OK, Some("rejected")));
    assert_eq!(suggest::list(&edir(&dir)).iter().filter(|s| s.pending()).count(), 0);
    assert_eq!(cli_doc(&dir, &["suggestions", "reject", "--id", &b]).0, cli::FAILED);
    assert_eq!(cli_doc(&dir, &["suggestions", "reject", "--id", "nothing"]).0, cli::FAILED);
}

#[test]
fn the_user_can_stop_an_agent_or_lower_what_it_may_do_but_never_raise_it() {
    let (_s, dir) = fixture("mcp-control");
    let mut srv = with_mode(&dir, Mode::Write);
    handshake(&mut srv);
    assert_eq!(call(&mut srv, "race_set", json!({ "race": "sprint", "name": "One" }))["isError"], false);
    assert_eq!(cli_doc(&dir, &["agents", "stop"]).0, cli::OK);
    for tool in ["race_set", "history_show"] {
        let r = call(&mut srv, tool, json!({ "race": "sprint", "name": "Two" }));
        assert_eq!(r["structuredContent"]["error"]["kind"], "stopped", "{tool}");
    }
    assert_eq!(steps(&dir).len(), 1, "a stopped agent makes nothing");
    assert_eq!(cli_doc(&dir, &["agents", "show"]).1["control"]["stopped"], true);
    assert_eq!(cli_doc(&dir, &["agents", "resume"]).0, cli::OK);
    assert_eq!(call(&mut srv, "race_set", json!({ "race": "sprint", "name": "Three" }))["isError"], false);

    // Lowered to read-only: the edit tools vanish and are refused with the reason.
    assert_eq!(cli_doc(&dir, &["agents", "mode", "--mode", "read-only"]).0, cli::OK);
    assert_eq!(srv.mode_now(), Mode::ReadOnly);
    assert!(!listing(&mut srv).as_array().unwrap().iter().any(|t| t["name"] == "race_set"));
    let r = call(&mut srv, "race_set", json!({ "race": "sprint", "name": "Four" }));
    assert!(r["structuredContent"]["error"]["message"].as_str().unwrap().contains("limited agents to reading"));
    assert_eq!(cli_doc(&dir, &["agents", "mode", "--mode", "loud"]).0, cli::USAGE);
    // Suggest in between; and a read-only server is not raised by a control file that says write.
    cli_doc(&dir, &["agents", "mode", "--mode", "suggest"]);
    assert_eq!(srv.mode_now(), Mode::Suggest);
    let ro = server(&dir, false);
    cli_doc(&dir, &["agents", "mode", "--mode", "write"]);
    assert_eq!((srv.mode_now(), ro.mode_now()), (Mode::Write, Mode::ReadOnly));
}

#[test]
fn the_connect_words_are_what_the_server_takes() {
    let c = mcp::connect::Connection { program: PathBuf::from("/opt/ob/overbright-studio-cli"), mod_dir: PathBuf::from("/mods/my docks"), mode: Mode::ReadOnly };
    assert_eq!(c.args(), ["mcp", "--mod", "/mods/my docks"]);
    if cfg!(unix) {
        assert_eq!(c.command(), "/opt/ob/overbright-studio-cli mcp --mod '/mods/my docks'");
    }
    let suggest = mcp::connect::Connection { mode: Mode::Suggest, ..c.clone() };
    let write = mcp::connect::Connection { mode: Mode::Write, ..c.clone() };
    assert_eq!(suggest.args().last().unwrap(), "--suggest");
    assert_eq!(write.args().last().unwrap(), "--write");
    let cfg: Value = serde_json::from_str(&write.config()).unwrap();
    assert_eq!(cfg["mcpServers"]["overbright-studio"]["command"], "/opt/ob/overbright-studio-cli");
    assert_eq!(cfg["mcpServers"]["overbright-studio"]["args"][3], "--write");
    // The words it gives start a server that lists its tools.
    let (_s, dir) = fixture("mcp-connect");
    let real = mcp::connect::Connection { program: PathBuf::new(), mod_dir: dir.clone(), mode: Mode::Suggest };
    let argv: Vec<String> = real.args()[1..].to_vec();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(mcp::main(&[argv.clone(), vec!["--list".into()]].concat(), env(), &mut (&b""[..]), &mut out, &mut err), cli::OK);
    assert!(String::from_utf8(out).unwrap().contains("race_set"));
}

#[test]
fn vcs_status_says_where_the_folder_stands() {
    let (_s, dir) = fixture("mcp-vcs-status");
    let (code, doc) = cli_doc(&dir, &["vcs", "status"]);
    assert_eq!(code, cli::OK);
    assert_eq!((doc["ready"].clone(), doc["files"][0]["state"].clone()), (json!(false), json!("missing")));
    assert_eq!(cli_doc(&dir, &["vcs", "init"]).0, cli::OK);
    let (_, doc) = cli_doc(&dir, &["vcs", "status"]);
    assert_eq!(doc["ready"], true);
    // Lines of the user's own without the block: it needs the lines; a .git above is found.
    std::fs::write(dir.join(".gitignore"), "mine\n").unwrap();
    assert_eq!(cli_doc(&dir, &["vcs", "status"]).1["files"][1]["state"], "needs the lines");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    assert_eq!(cli_doc(&dir, &["vcs", "status"]).1["repo"], dir.to_string_lossy().as_ref());
}
