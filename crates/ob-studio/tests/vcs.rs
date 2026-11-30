//! The per-field git merge (docs/modding/studio-cli.md, "Version control"), with real git repositories in a
//! temporary folder: two branches that edit one record in different fields merge cleanly, two that edit the same
//! field leave a conflict entry (never a text marker in the file) that `vcs resolve` decides as a history step.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use ob_asset_format::records as rec;
use ob_map::tools::map::format::MapMod;
use ob_map::tools::map::store;
use ob_studio::cli::{self, Env};
use ob_studio::vcs_merge;
use ob_testkit::Scratch;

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

const BIN: &str = env!("CARGO_BIN_EXE_overbright-studio-cli");

fn git(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .expect("git runs");
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn must(dir: &Path, args: &[&str]) {
    let (ok, out) = git(dir, args);
    assert!(ok, "git {args:?}: {out}");
}

fn cli_json(dir: &Path, words: &[&str]) -> (i32, Value) {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let mut argv: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    argv.extend(["--mod".into(), dir.to_string_lossy().into_owned(), "--json".into(), "--no-inbox".into()]);
    let env = env();
    let code = cli::run(&argv, &env, &mut out, &mut err);
    (code, serde_json::from_slice(&out).unwrap_or(Value::Null))
}

/// A repository holding a mod, set up with `vcs init` (the driver named by the real program).
fn repo(tag: &str, files: &[(&str, &str)]) -> (Scratch, PathBuf) {
    let s = Scratch::new(tag);
    let dir = s.path().join("mod");
    std::fs::create_dir_all(&dir).unwrap();
    must(&dir, &["init", "-q", "-b", "main"]);
    for (name, text) in files {
        let p = dir.join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    let done = ob_studio::vcs::init_with(&dir, Path::new(BIN)).unwrap();
    assert!(done.iter().any(|(w, _)| *w == "merge driver"));
    must(&dir, &["add", "-A"]);
    must(&dir, &["commit", "-q", "-m", "base"]);
    (s, dir)
}

fn edit(dir: &Path, name: &str, f: impl Fn(&str) -> String) {
    let p = dir.join(name);
    let t = std::fs::read_to_string(&p).unwrap();
    std::fs::write(p, f(&t)).unwrap();
}

fn branch_edit(dir: &Path, branch: &str, name: &str, f: impl Fn(&str) -> String) {
    must(dir, &["checkout", "-q", "-b", branch, "main"]);
    edit(dir, name, f);
    must(dir, &["commit", "-q", "-a", "-m", branch]);
}

const BASE: &str = "overbright-map 1\nname = Docks\n\n[prop.add]\nid = a1\nregion = L4RA\nsolid = XO_CONE_01\nposition = 1 2 3\nrotation = 1 0 0 0 1 0 0 0 1\n";

fn base_map() -> String {
    MapMod::parse(BASE).unwrap().write()
}

#[test]
fn a_map_edited_in_different_fields_on_two_branches_merges_cleanly() {
    let (_s, dir) = repo("vcs-map-clean", &[(store::FILE, &base_map())]);
    branch_edit(&dir, "moved", store::FILE, |t| t.replace("position = 1 2 3", "position = 9 2 3"));
    branch_edit(&dir, "turned", store::FILE, |t| t.replace("rotation = 1 0 0 0 1 0 0 0 1", "rotation = 0 1 0 -1 0 0 0 0 1"));
    let (ok, out) = git(&dir, &["merge", "-q", "--no-edit", "moved"]);
    assert!(ok, "{out}");
    let text = std::fs::read_to_string(dir.join(store::FILE)).unwrap();
    assert!(text.contains("position = 9 2 3") && text.contains("rotation = 0 1 0 -1 0 0 0 0 1"), "{text}");
    assert!(MapMod::parse(&text).is_ok());
    assert!(vcs_merge::read(&dir.join(store::EDITOR_DIR)).is_empty());
}

#[test]
fn two_records_edited_in_different_fields_merge_and_the_same_field_is_a_conflict_entry() {
    let file = |mass: f64, suv: f64| {
        let mut f = rec::File::new(rec::CAR);
        f.set("AAA", "mass", mass, None).unwrap();
        f.set("AAA", "suv", suv, None).unwrap();
        ob_studio::records::write(&f)
    };
    let name = "records/car.toml";
    let (_s, dir) = repo("vcs-record", &[(store::FILE, &base_map()), (name, &file(1.0, 0.0))]);
    branch_edit(&dir, "heavier", name, |_| file(1.5, 0.0));
    must(&dir, &["checkout", "-q", "main"]);
    branch_edit(&dir, "suv", name, |_| file(1.0, 1.0));
    must(&dir, &["checkout", "-q", "main"]);
    branch_edit(&dir, "heavy2", name, |_| file(2.0, 0.0));
    // Different fields of the one record: clean, both changes in the file.
    must(&dir, &["checkout", "-q", "heavier"]);
    let (ok, out) = git(&dir, &["merge", "-q", "--no-edit", "suv"]);
    assert!(ok, "{out}");
    let text = std::fs::read_to_string(dir.join(name)).unwrap();
    assert_eq!(text, file(1.5, 1.0), "mass from one branch, suv from the other");
    assert!(vcs_merge::read(&dir.join(store::EDITOR_DIR)).is_empty());
    // The same field changed two ways: git stops, the file holds ours without a marker, and an entry lists it.
    let (ok, out) = git(&dir, &["merge", "-q", "--no-edit", "heavy2"]);
    assert!(!ok, "{out}");
    let text = std::fs::read_to_string(dir.join(name)).unwrap();
    assert!(!text.contains("<<<<") && !text.contains(">>>>") && !text.contains("====="), "{text}");
    assert_eq!(text, file(1.5, 1.0), "ours stays in the file");
    let list = vcs_merge::read(&dir.join(store::EDITOR_DIR));
    assert_eq!(list.len(), 1, "{list:?}");
    assert_eq!((list[0].doc.as_str(), list[0].item.as_str()), (name, "car:AAA@mass"));
}

#[test]
fn a_conflicting_field_is_decided_as_a_history_step() {
    let (_s, dir) = repo("vcs-resolve", &[(store::FILE, &base_map())]);
    branch_edit(&dir, "ours", store::FILE, |t| t.replace("position = 1 2 3", "position = 9 2 3"));
    branch_edit(&dir, "theirs", store::FILE, |t| t.replace("position = 1 2 3", "position = 5 5 5"));
    must(&dir, &["checkout", "-q", "ours"]);
    let (ok, out) = git(&dir, &["merge", "-q", "--no-edit", "theirs"]);
    assert!(!ok, "{out}");
    let (code, doc) = cli_json(&dir, &["vcs", "conflicts"]);
    assert_eq!(code, cli::OK);
    let c = &doc["conflicts"][0];
    assert_eq!((c["item"].as_str(), c["field"].as_str()), (Some("prop:add/a1"), Some("position")));
    let steps = |d: &Path| cli_json(d, &["history", "show"]).1["steps"].as_array().map_or(0, Vec::len);
    let before = steps(&dir);
    let args = |pick: &'static str| ["vcs", "resolve", "--doc", store::FILE, "--item", "prop:add/a1", "--field", "position", "--pick", pick];
    let (code, doc) = cli_json(&dir, &args("theirs"));
    assert_eq!(code, cli::OK, "{doc}");
    let text = std::fs::read_to_string(dir.join(store::FILE)).unwrap();
    assert!(text.contains("position = 5 5 5"), "{text}");
    assert_eq!(steps(&dir), before + 1, "theirs is a step");
    assert!(vcs_merge::read(&dir.join(store::EDITOR_DIR)).is_empty(), "the entry left the list");
    // Keeping ours is a step too, even though the file already holds it.
    let (_s2, d2) = repo("vcs-resolve-ours", &[(store::FILE, &base_map())]);
    branch_edit(&d2, "ours", store::FILE, |t| t.replace("position = 1 2 3", "position = 9 2 3"));
    branch_edit(&d2, "theirs", store::FILE, |t| t.replace("position = 1 2 3", "position = 5 5 5"));
    must(&d2, &["checkout", "-q", "ours"]);
    assert!(!git(&d2, &["merge", "-q", "--no-edit", "theirs"]).0);
    let n = steps(&d2);
    assert_eq!(cli_json(&d2, &args("ours")).0, cli::OK);
    assert_eq!(steps(&d2), n + 1, "ours is a step");
    assert!(std::fs::read_to_string(d2.join(store::FILE)).unwrap().contains("position = 9 2 3"));
    // An edited value.
    let (_s3, d3) = repo("vcs-resolve-edit", &[(store::FILE, &base_map())]);
    branch_edit(&d3, "ours", store::FILE, |t| t.replace("position = 1 2 3", "position = 9 2 3"));
    branch_edit(&d3, "theirs", store::FILE, |t| t.replace("position = 1 2 3", "position = 5 5 5"));
    must(&d3, &["checkout", "-q", "ours"]);
    assert!(!git(&d3, &["merge", "-q", "--no-edit", "theirs"]).0);
    let mut a: Vec<&str> = args("value").to_vec();
    a.extend(["--value", "[7.0,7.0,7.0]"]);
    assert_eq!(cli_json(&d3, &a).0, cli::OK);
    assert!(std::fs::read_to_string(d3.join(store::FILE)).unwrap().contains("position = 7 7 7"));
}

#[test]
fn init_sets_the_driver_and_status_says_so() {
    let (_s, dir) = repo("vcs-status", &[(store::FILE, &base_map())]);
    let (_, doc) = cli_json(&dir, &["vcs", "status"]);
    assert_eq!(doc["driver"], "ready");
    assert_eq!(doc["ready"], true);
    let attrs = std::fs::read_to_string(dir.join(".gitattributes")).unwrap();
    assert!(attrs.contains("map.obmap merge=overbright-studio") && attrs.contains("records/car.toml merge=overbright-studio"));
}
