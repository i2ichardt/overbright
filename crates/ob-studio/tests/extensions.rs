//! Extensions (docs/modding/studio-cli.md, "Extensions"): the install dialog's list is made before anything is
//! copied, nothing runs at install, an installed extension can be turned off and removed, and a manifest that asks
//! to write the game's folder or the saves is refused.

use std::path::{Path, PathBuf};

use serde_json::Value;

use ob_studio::cli::{self, Env};
use ob_studio::extensions as ext;
use ob_testkit::Scratch;

const MANIFEST: &str = r#"
format = "overbright-extension/1"
name = "slope-tools"
title = "Slope tools"
version = "1.2.0"
author = "Someone"

[[tool]]
name = "slope-report"
summary = "Report the steepest roads"
command = ["python3", "slope.py", "{mod}"]
read = ["mod"]
write = ["output"]

[[form]]
name = "bridge"
file = "forms/bridge.toml"

[[rule]]
name = "no-steep"
file = "rules/no-steep.toml"

[[mcp]]
name = "slope-agent"
command = ["python3", "slope.py", "--agent"]
read = ["mod"]
"#;

fn source(dir: &Path, manifest: &str) -> PathBuf {
    let s = dir.join("src");
    std::fs::create_dir_all(s.join("forms")).unwrap();
    std::fs::create_dir_all(s.join("rules")).unwrap();
    std::fs::write(s.join(ext::FILE), manifest).unwrap();
    std::fs::write(s.join("forms/bridge.toml"), "# form\n").unwrap();
    std::fs::write(s.join("rules/no-steep.toml"), "# rule\n").unwrap();
    // A program that would leave a mark if anything ran it at install.
    std::fs::write(s.join("slope.py"), "import pathlib; pathlib.Path('RAN').write_text('x')\n").unwrap();
    s
}

fn env() -> Env {
    Env {
        game: Some(PathBuf::from("game")),
        game_source: "NFSU2_ROOT",
        world: Box::new(|_, _| Ok(ob_assets::world::World::default())),
        media: Box::new(|_| Box::new(ob_studio::browser::media::GivenMedia::default())),
        assets: Box::new(|_| Box::new(ob_menus::tools::map::assets::GivenAssets::default())),
        poll: std::time::Duration::from_millis(5),
        author: std::cell::RefCell::new(cli::AUTHOR.to_string()),
        records: Box::new(|_, _| Ok(Vec::new())),
        texts: Box::new(|_, _| Ok(Vec::new())),
        studio: PathBuf::from("no-studio-folder"),
    }
}

fn cli_json(words: &[&str]) -> (i32, Value) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut argv: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    argv.push("--json".into());
    let code = cli::run(&argv, &env(), &mut out, &mut err);
    (code, serde_json::from_slice(&out).unwrap_or(Value::Null))
}

#[test]
fn the_dialog_lists_what_it_adds_and_may_touch_before_anything_is_copied() {
    let s = Scratch::new("ext-plan");
    let src = source(s.path(), MANIFEST);
    let root = s.path().join("installed");
    let plan = ext::plan(&root, &src).unwrap();
    let text = plan.lines().join("\n");
    for want in [
        "Slope tools 1.2.0",
        "External tools: 1",
        "slope-report - Report the steepest roads (runs `python3 slope.py {mod}`; reads the open mod's folder; writes a folder you choose when you start it)",
        "Forms: 1",
        "Check rules: 1",
        "MCP tools: 1",
        "May read: the open mod's folder",
        "May write: a folder you choose when you start it",
        "Never touches your saves or the game's folder",
        "Nothing runs when it is installed",
    ] {
        assert!(text.contains(want), "{want}\n{text}");
    }
    assert!(!root.exists(), "making the list copies nothing");
}

#[test]
fn install_copies_files_runs_nothing_and_can_be_turned_off_and_removed() {
    let s = Scratch::new("ext-install");
    let src = source(s.path(), MANIFEST);
    let root = s.path().join("installed");
    let plan = ext::plan(&root, &src).unwrap();
    let i = ext::install(&root, &plan).unwrap();
    assert!(i.enabled && root.join("slope-tools/forms/bridge.toml").is_file());
    assert!(!root.join("slope-tools/RAN").exists() && !s.path().join("RAN").exists(), "nothing ran");
    assert_eq!(ext::enabled(&root).len(), 1);
    ext::set_enabled(&root, "slope-tools", false).unwrap();
    assert!(ext::enabled(&root).is_empty(), "off: the loaders skip it");
    assert!(!ext::list(&root)[0].enabled && root.join("slope-tools").is_dir(), "its files stay");
    // A new version replaces it and keeps it off.
    let again = ext::plan(&root, &src).unwrap();
    assert_eq!(again.replaces.as_deref(), Some("1.2.0"));
    ext::install(&root, &again).unwrap();
    assert!(!ext::list(&root)[0].enabled);
    ext::set_enabled(&root, "slope-tools", true).unwrap();
    ext::remove(&root, "slope-tools").unwrap();
    assert!(ext::list(&root).is_empty() && !root.join("slope-tools").exists());
    assert!(ext::remove(&root, "../x").is_err());
    assert!(src.join(ext::FILE).is_file(), "the source is left as it was");
}

#[test]
fn a_zip_installs_the_same_and_unsafe_ones_are_refused() {
    let s = Scratch::new("ext-zip");
    let root = s.path().join("installed");
    let z = ob_formats::formats::zip::build(&[
        (ext::FILE, MANIFEST.as_bytes(), 0),
        ("forms/bridge.toml", b"# form\n", 0),
        ("rules/no-steep.toml", b"# rule\n", 0),
    ]);
    let path = s.path().join("slope.zip");
    std::fs::write(&path, z).unwrap();
    let plan = ext::plan(&root, &path).unwrap();
    assert_eq!(plan.files.len(), 3);
    ext::install(&root, &plan).unwrap();
    assert!(root.join("slope-tools/rules/no-steep.toml").is_file());
    // A name that climbs out is left out by the archive reader: it is never in the plan, so never written.
    let bad = ob_formats::formats::zip::build(&[
        (ext::FILE, MANIFEST.as_bytes(), 0),
        ("forms/bridge.toml", b"# form\n", 0),
        ("rules/no-steep.toml", b"# rule\n", 0),
        ("../escape.txt", b"x", 0),
    ]);
    let bad_path = s.path().join("bad.zip");
    std::fs::write(&bad_path, bad).unwrap();
    let bad_plan = ext::plan(&root, &bad_path).unwrap();
    assert!(bad_plan.files.iter().all(|f| !f.rel.contains("escape")), "{:?}", bad_plan.files);
    // A file the manifest names that is not there.
    let missing = ob_formats::formats::zip::build(&[(ext::FILE, MANIFEST.as_bytes(), 0)]);
    let mp = s.path().join("missing.zip");
    std::fs::write(&mp, missing).unwrap();
    assert!(ext::plan(&root, &mp).unwrap_err().contains("which is not in the extension"));
}

#[test]
fn a_manifest_that_writes_the_game_or_the_saves_is_refused_by_the_command_too() {
    let s = Scratch::new("ext-refuse");
    let root = s.path().join("installed");
    let src = source(s.path(), &MANIFEST.replace("write = [\"output\"]", "write = [\"game\"]"));
    let (code, doc) = cli_json(&["ext", "install", "--from", src.to_str().unwrap(), "--yes", "--folder", root.to_str().unwrap()]);
    assert_eq!(code, cli::FAILED);
    assert!(doc["error"]["message"].as_str().unwrap().contains("may not write the game's folder"), "{doc}");
    assert!(!root.exists(), "nothing was copied");
}

#[test]
fn the_command_line_shows_first_and_installs_with_yes() {
    let s = Scratch::new("ext-cli");
    let src = source(s.path(), MANIFEST);
    let root = s.path().join("installed");
    let (from, folder) = (src.to_str().unwrap(), root.to_str().unwrap());
    let (code, doc) = cli_json(&["ext", "install", "--from", from, "--folder", folder]);
    assert_eq!((code, doc["outcome"].clone()), (cli::OK, Value::from("shown")));
    assert!(!root.exists());
    assert_eq!(cli_json(&["ext", "install", "--from", from, "--yes", "--folder", folder]).0, cli::OK);
    let (_, doc) = cli_json(&["ext", "list", "--folder", folder]);
    assert_eq!(doc["extensions"][0]["adds"], "1 tool, 1 form, 1 rule, 1 MCP tool");
    assert_eq!(cli_json(&["ext", "off", "--name", "slope-tools", "--folder", folder]).0, cli::OK);
    assert_eq!(cli_json(&["ext", "list", "--folder", folder]).1["extensions"][0]["enabled"], false);
    assert_eq!(cli_json(&["ext", "remove", "--name", "slope-tools", "--folder", folder]).0, cli::USAGE, "asks first");
    assert_eq!(cli_json(&["ext", "remove", "--name", "slope-tools", "--yes", "--folder", folder]).0, cli::OK);
    assert!(ext::list(&root).is_empty());
}
