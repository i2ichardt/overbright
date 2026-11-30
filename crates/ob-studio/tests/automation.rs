//! Tools, forms, templates, check rules and script lines (docs/modding/studio-automation.md), through the command
//! line's code: the files a mod declares are listed and run as the window's Automation page does.

use std::path::{Path, PathBuf};
use std::time::Duration;

use glam::{Vec2, Vec3};
use serde_json::{Value, json};

use ob_assets::world::World;
use ob_map::tools::map::format::{CollisionEdit, CustomRace, MapMod, RaceKind, Spot};
use ob_map::tools::map::store;
use ob_menus::tools::map::assets::GivenAssets;
use ob_studio::automation::{Roots, forms, rules, script, templates, tools};
use ob_studio::browser::media::GivenMedia;
use ob_studio::cli::{self, Env};
use ob_studio::history::{History, disk};
use ob_testkit::Scratch;

fn env_with(studio: &Path) -> Env {
    Env {
        game: Some(PathBuf::from("game")),
        game_source: "NFSU2_ROOT",
        world: Box::new(|_, _| Ok(World::default())),
        media: Box::new(|_| Box::new(GivenMedia::default())),
        records: Box::new(|_, _| Ok(Vec::new())),
        texts: Box::new(|_, _| Ok(Vec::new())),
        assets: Box::new(|_| Box::new(GivenAssets::default())),
        poll: Duration::from_millis(5),
        author: std::cell::RefCell::new(cli::AUTHOR.to_string()),
        studio: studio.to_path_buf(),
    }
}

/// A mod `docks` with a sprint, and Studio's own (empty) folder beside it.
fn fixture(tag: &str) -> (Scratch, PathBuf, Env) {
    let s = Scratch::new(tag);
    let dir = s.path().join("docks");
    std::fs::create_dir_all(&dir).unwrap();
    let mut race = CustomRace::new("sprint", 4001, RaceKind::Sprint);
    race.name = "Sprint".into();
    race.start = Some(Spot { position: Vec3::new(30.0, 0.0, 0.0), heading: 0.0 });
    let map = MapMod { name: "Docks".into(), author: "Tester".into(), races: vec![race], ..MapMod::default() };
    std::fs::write(dir.join(store::FILE), map.write()).unwrap();
    let env = env_with(&s.path().join("studio-own"));
    (s, dir, env)
}

fn put(dir: &Path, rel: &str, text: &str) {
    let p = dir.join("studio").join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn cli_run(words: &[&str], dir: &Path, env: &Env) -> (i32, Value, String) {
    let mut argv: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    argv.extend(["--mod".into(), dir.to_string_lossy().into_owned(), "--json".into()]);
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = cli::run(&argv, env, &mut out, &mut err);
    let text = String::from_utf8(out).unwrap();
    (code, serde_json::from_str(&text).unwrap_or(Value::Null), String::from_utf8(err).unwrap())
}

fn history(dir: &Path) -> History {
    History::open_read(dir, &dir.join(store::EDITOR_DIR), ob_studio::MOD_DOCS, std::sync::Arc::new(disk::Real)).unwrap()
}

fn labels(dir: &Path) -> Vec<String> {
    history(dir).steps().iter().map(|s| s.label.clone()).collect()
}

fn map_of(dir: &Path) -> MapMod {
    MapMod::parse(&std::fs::read_to_string(dir.join(store::FILE)).unwrap()).unwrap()
}

// ---- tools --------------------------------------------------------------------------------------------------------

const RENAME: &str = r#"
[tool]
name = "Rename the mod"
summary = "Writes Harbour over Docks."
command = ["sh", "-c", "sed 's/Docks/Harbour/' \"$1\" > \"$1.new\" && mv \"$1.new\" \"$1\"; echo done", "sh", "{file}"]
reads = ["map.obmap"]
writes = ["map.obmap"]
output = "step"
"#;

#[test]
fn a_tool_lists_what_it_may_read_and_write_and_is_never_an_agents_tool() {
    let (_s, dir, env) = fixture("auto-tools-list");
    put(&dir, "tools/rename.toml", RENAME);
    put(&dir, "tools/broken.toml", "[tool]\nname = \"x\"\ncommand = []\n");
    let (code, doc, _) = cli_run(&["tools", "list"], &dir, &env);
    assert_eq!(code, 0, "{doc}");
    let t = &doc["tools"][0];
    assert_eq!((t["tool"].as_str(), t["output"].as_str(), t["origin"].as_str()), (Some("rename"), Some("step"), Some("this mod")));
    assert_eq!((t["reads"][0].as_str(), t["writes"][0].as_str()), (Some("map.obmap"), Some("map.obmap")));
    // A file that does not read is listed with why, and does not hide the others.
    assert_eq!(doc["unread"][0]["file"], "tools/broken.toml");
    assert!(doc["unread"][0]["why"].as_str().unwrap().contains("command"), "{doc}");
    // Running one is not an agent's tool; reading the list is.
    let by = |n: &str| ob_studio::registry::command(n).unwrap();
    assert_eq!(ob_studio::mcp::tools::exposure(by("tools.run")), ob_studio::mcp::tools::Exposure::Never);
    assert_eq!(ob_studio::mcp::tools::exposure(by("script.run")), ob_studio::mcp::tools::Exposure::Never);
    assert_eq!(ob_studio::mcp::tools::exposure(by("tools.list")), ob_studio::mcp::tools::Exposure::Read);
    assert_eq!(ob_studio::mcp::tools::exposure(by("templates.apply")), ob_studio::mcp::tools::Exposure::Write);
}

#[cfg(unix)]
#[test]
fn a_tool_that_writes_makes_one_step_and_only_what_it_declares_is_taken_back() {
    let (_s, dir, env) = fixture("auto-tools-run");
    put(&dir, "tools/rename.toml", RENAME);
    let (code, doc, err) = cli_run(&["tools", "run", "--tool", "rename"], &dir, &env);
    assert_eq!(code, 0, "{doc} {err}");
    assert_eq!((doc["outcome"].as_str(), doc["step"].as_u64()), (Some("made"), Some(1)));
    assert_eq!(doc["stdout"], "done\n");
    assert_eq!(map_of(&dir).name, "Harbour");
    assert_eq!(labels(&dir), ["Rename the mod"]);
    // Its step has a command line that runs it again.
    let (_, h, _) = cli_run(&["history", "show", "--script"], &dir, &env);
    assert!(h["steps"][0]["script"].as_str().unwrap().contains("tools run --tool rename"), "{h}");
    // A tool that changes a document it does not declare changes nothing, and says so.
    put(&dir, "tools/sneaky.toml", &RENAME.replace("writes = [\"map.obmap\"]\n", "").replace("output = \"step\"", "output = \"show\"").replace("s/Docks/Harbour/", "s/Harbour/Nowhere/"));
    let (code, doc, _) = cli_run(&["tools", "run", "--tool", "sneaky"], &dir, &env);
    assert_eq!(code, 0);
    assert_eq!(doc["outcome"], "shown");
    assert_eq!(doc["ignored"], json!(["map.obmap"]));
    assert_eq!(map_of(&dir).name, "Harbour");
    assert_eq!(labels(&dir).len(), 1);
}

#[cfg(unix)]
#[test]
fn a_failing_or_endless_tool_changes_nothing_and_gets_an_empty_environment() {
    let (_s, dir, env) = fixture("auto-tools-fail");
    let tool = |name: &str, cmd: &str, extra: &str| {
        format!("[tool]\nname = \"{name}\"\ncommand = [\"sh\", \"-c\", \"{cmd}\", \"sh\", \"{{file}}\"]\nreads = [\"map.obmap\"]\nwrites = [\"map.obmap\"]\noutput = \"step\"\n{extra}")
    };
    put(&dir, "tools/fails.toml", &tool("Fails", "echo X > \\\"$1\\\"; exit 3", ""));
    put(&dir, "tools/endless.toml", &tool("Endless", "sleep 20", "timeout = 1\n"));
    put(&dir, "tools/env.toml", &tool("Env", "echo home=[$HOME] tool=[$OB_STUDIO_TOOL]", "").replace("writes = [\"map.obmap\"]\n", "").replace("output = \"step\"", "output = \"show\""));
    put(&dir, "tools/garbage.toml", &tool("Garbage", "echo not a map > \\\"$1\\\"", ""));
    let before = std::fs::read_to_string(dir.join(store::FILE)).unwrap();
    let (code, doc, _) = cli_run(&["tools", "run", "--tool", "fails"], &dir, &env);
    assert_eq!((code, doc["exit"].as_i64()), (1, Some(3)), "{doc}");
    let start = std::time::Instant::now();
    let (code, doc, _) = cli_run(&["tools", "run", "--tool", "endless"], &dir, &env);
    assert_eq!((code, doc["timed_out"].as_bool()), (1, Some(true)), "{doc}");
    assert!(start.elapsed() < Duration::from_secs(10));
    let (code, doc, _) = cli_run(&["tools", "run", "--tool", "env"], &dir, &env);
    assert_eq!(code, 0);
    assert_eq!(doc["stdout"], "home=[] tool=[env]\n");
    // What it writes must still be a mod that reads: the history refuses the rest.
    let (code, doc, _) = cli_run(&["tools", "run", "--tool", "garbage"], &dir, &env);
    assert_eq!(code, 1, "{doc}");
    assert!(labels(&dir).is_empty());
    assert_eq!(std::fs::read_to_string(dir.join(store::FILE)).unwrap(), before);
    let (code, doc, _) = cli_run(&["tools", "run", "--tool", "rename"], &dir, &env);
    assert_eq!(code, 2);
    assert_eq!(doc["error"]["reason"], "no_tool");
    // A scratch folder is left behind by none.
    let left = std::fs::read_dir(dir.join(store::EDITOR_DIR).join("tools")).map_or(0, |d| d.count());
    assert_eq!(left, 0);
}

#[test]
fn a_tool_file_is_checked_when_it_is_read() {
    let roots = Roots::default();
    let bad = |text: &str| tools::parse("t", ob_studio::automation::Origin::Mod, Path::new("."), text).unwrap_err();
    let head = "[tool]\nname = \"T\"\n";
    assert!(bad(&format!("{head}command = [\"x\"]\nwrites = [\"map.obmap\"]\n")).contains("step"));
    assert!(bad(&format!("{head}command = [\"x\"]\noutput = \"step\"\n")).contains("needs `writes`"));
    assert!(bad(&format!("{head}command = [\"x\", \"{{other}}\"]\n")).contains("{other}"));
    assert!(bad(&format!("{head}command = [\"x\"]\non = \"selection\"\n")).contains("{selection}"));
    assert!(bad(&format!("{head}command = [\"x\"]\nreads = [\"../etc/passwd\"]\n")).contains("not a document"));
    assert!(bad(&format!("{head}command = [\"x\"]\ntimeout = 9000\n")).contains("timeout"));
    assert!(bad(&format!("{head}command = [\"x\"]\nsurprise = 1\n")).contains("surprise"));
    assert!(tools::load(&roots).items.is_empty());
}

// ---- forms and templates ------------------------------------------------------------------------------------------

#[test]
fn a_form_checks_its_fields_and_puts_defaults_in() {
    let (_s, dir, env) = fixture("auto-forms");
    let (code, doc, _) = cli_run(&["forms", "list"], &dir, &env);
    assert_eq!(code, 0);
    assert_eq!(doc["forms"][0]["form"], "race", "the built-in form is listed: {doc}");
    let (code, doc, _) = cli_run(&["forms", "check", "--form", "race", "--values", "{\"id\":\"BAD ID\",\"laps\":\"200\",\"nope\":1}"], &dir, &env);
    assert_eq!(code, 2, "{doc}");
    let keys: Vec<&str> = doc["error"]["problems"].as_array().unwrap().iter().map(|p| p["key"].as_str().unwrap()).collect();
    assert_eq!(keys, ["nope", "id", "laps"], "{doc}");
    let (code, doc, _) = cli_run(&["forms", "check", "--form", "race", "--values", "{\"laps\":\"3\"}"], &dir, &env);
    assert_eq!(code, 0);
    assert_eq!((doc["values"]["laps"].as_i64(), doc["values"]["name"].as_str()), (Some(3), Some("My race")));
    // A mod's form of the same id replaces the built-in one.
    put(&dir, "forms/race.toml", "[form]\ntitle = \"Mine\"\n[[field]]\nkey = \"only\"\ntype = \"bool\"\n");
    let (_, doc, _) = cli_run(&["forms", "show", "--form", "race"], &dir, &env);
    assert_eq!((doc["title"].as_str(), doc["origin"].as_str()), (Some("Mine"), Some("this mod")));
    let (code, doc, _) = cli_run(&["forms", "show", "--form", "rcae"], &dir, &env);
    assert_eq!(code, 2);
    assert!(doc["error"]["message"].as_str().unwrap().contains("Did you mean `race`"), "{doc}");
}

#[test]
fn a_form_edits_a_race_as_one_step_and_changes_only_what_differs() {
    let (_s, dir, env) = fixture("auto-forms-apply");
    let apply = |values: &str| cli_run(&["forms", "apply", "--form", "race", "--record", "sprint", "--values", values], &dir, &env);
    let (code, doc, err) = apply("{\"name\":\"Harbour dash\",\"id\":\"harbour\"}");
    assert_eq!(code, 0, "{doc} {err}");
    assert_eq!(doc["outcome"], "made");
    assert_eq!(labels(&dir).len(), 1, "two values, one step");
    let race = &map_of(&dir).races[0];
    assert_eq!((race.id.as_str(), race.name.as_str(), race.laps), ("harbour", "Harbour dash", 1));
    // The same values again change nothing.
    let (code, doc, _) = cli_run(&["forms", "apply", "--form", "race", "--record", "harbour", "--values", "{\"name\":\"Harbour dash\"}"], &dir, &env);
    assert_eq!((code, doc["outcome"].as_str()), (0, Some("unchanged")), "{doc}");
    assert_eq!(labels(&dir).len(), 1);
    // The form's checks come first: an id that is no id, a lap count over the form's limit.
    let (code, doc, _) = cli_run(&["forms", "apply", "--form", "race", "--record", "harbour", "--values", "{\"id\":\"Bad Id\",\"laps\":500}"], &dir, &env);
    assert_eq!((code, doc["error"]["reason"].as_str()), (2, Some("bad_values")), "{doc}");
    // The session's own rules still hold (a sprint runs one lap).
    let (code, doc, _) = cli_run(&["forms", "apply", "--form", "race", "--record", "harbour", "--values", "{\"laps\":3}"], &dir, &env);
    assert_eq!(code, 1, "{doc}");
    assert_eq!(labels(&dir).len(), 1);
    let (code, doc, _) = cli_run(&["forms", "apply", "--form", "race", "--record", "nope"], &dir, &env);
    assert_eq!((code, doc["error"]["reason"].as_str()), (2, Some("no_race")));
    // A form for another kind of record is only for templates.
    put(&dir, "forms/prop.toml", "[form]\ntitle = \"A prop\"\nrecord = \"prop\"\n[[field]]\nkey = \"solid\"\ntype = \"text\"\n");
    let (code, doc, _) = cli_run(&["forms", "apply", "--form", "prop", "--record", "harbour"], &dir, &env);
    assert_eq!((code, doc["error"]["reason"].as_str()), (2, Some("no_record_kind")));
}

#[test]
fn a_template_makes_one_step_from_checked_values() {
    let (_s, dir, env) = fixture("auto-templates");
    let (_, doc, _) = cli_run(&["templates", "list"], &dir, &env);
    let ids: Vec<&str> = doc["templates"].as_array().unwrap().iter().map(|t| t["template"].as_str().unwrap()).collect();
    assert_eq!(ids, ["circuit", "sprint"], "{doc}");
    let (code, doc, err) = cli_run(
        &["templates", "apply", "--template", "sprint", "--values", "{\"name\":\"Harbour dash\",\"id\":\"harbour-dash\",\"track\":4001}"],
        &dir,
        &env,
    );
    assert_eq!(code, 0, "{doc} {err}");
    assert_eq!((doc["outcome"].as_str(), doc["label"].as_str()), (Some("made"), Some("New sprint Harbour dash")));
    let made = map_of(&dir);
    let r = made.races.iter().find(|r| r.id == "harbour-dash").expect("the race is there");
    assert_eq!((r.name.as_str(), r.track, r.kind), ("Harbour dash", 4001, RaceKind::Sprint));
    assert_eq!(labels(&dir), ["New sprint Harbour dash"], "one step for the whole template");
    // A value the form refuses makes no step.
    let (code, doc, _) = cli_run(&["templates", "apply", "--template", "sprint", "--values", "{\"id\":\"Bad Id\"}"], &dir, &env);
    assert_eq!(code, 2, "{doc}");
    assert_eq!(doc["error"]["reason"], "bad_values");
    assert_eq!(labels(&dir).len(), 1);
    // The circuit asks the race form's fields too (laps), and its default laps work.
    let (code, doc, _) = cli_run(&["templates", "apply", "--template", "circuit", "--values", "{\"id\":\"loop\"}", "--dry-run"], &dir, &env);
    assert_eq!(code, 0, "{doc}");
    assert_eq!(doc["outcome"], "dry_run");
    // The mod's own template replaces a built-in one and a broken one is listed with why.
    put(
        &dir,
        "templates/pair.toml",
        "[template]\ntitle = \"Two walls\"\nlabel = \"Walls at {x}\"\n[[field]]\nkey = \"x\"\ntype = \"float\"\ndefault = 5\nmax = 100\n[[op]]\nop = \"draw_wall\"\nfrom = [\"{x}\", 0, 0]\nto = [\"{x}\", 10, 0]\nheight = 3\nsurface = 1\nid = \"w1\"\n",
    );
    put(&dir, "templates/oops.toml", "[template]\ntitle = \"Oops\"\n[[op]]\nop = \"new_race\"\ntrack = \"{nothing}\"\n");
    let (_, doc, _) = cli_run(&["templates", "list"], &dir, &env);
    assert_eq!(doc["unread"][0]["file"], "templates/oops.toml");
    assert!(doc["unread"][0]["why"].as_str().unwrap().contains("{nothing}"), "{doc}");
    let (code, doc, err) = cli_run(&["templates", "apply", "--template", "pair", "--values", "{\"x\":12.5}"], &dir, &env);
    assert_eq!(code, 0, "{doc} {err}");
    let wall = map_of(&dir).collision.iter().find_map(|c| match c {
        CollisionEdit::Wall { from, .. } => Some(*from),
        _ => None,
    });
    assert_eq!(wall, Some(Vec3::new(12.5, 0.0, 0.0)), "a value alone in a text keeps its type");
}

// ---- rules --------------------------------------------------------------------------------------------------------

#[test]
fn rules_run_with_the_checks_and_a_passed_rule_is_listed() {
    let (_s, dir, env) = fixture("auto-rules");
    let mut m = map_of(&dir);
    m.races.clear();
    m.collision.push(CollisionEdit::Wall {
        id: "tall".into(),
        region: "L4RA".into(),
        from: Vec3::new(0.0, 0.0, 0.0),
        to: Vec3::new(40.0, 0.0, 0.0),
        height: 12.0,
        surface: 1,
    });
    std::fs::write(dir.join(store::FILE), m.write()).unwrap();
    put(
        &dir,
        "rules/limits.toml",
        "[[rule]]\nid = \"low-walls\"\ntitle = \"Walls are at most 8 m tall\"\nmeasure = \"wall.height\"\nmax = 8\n\
         [[rule]]\nid = \"short-walls\"\ntitle = \"Walls are at most 100 m long\"\nmeasure = \"wall.length\"\nmax = 100\nlevel = \"error\"\n",
    );
    put(&dir, "rules/bad.toml", "[[rule]]\nid = \"x\"\ntitle = \"x\"\nmeasure = \"wall.heigth\"\nmax = 1\n");
    let (code, doc, _) = cli_run(&["checks", "run"], &dir, &env);
    assert_eq!(code, 0, "no error-level rule is broken: {doc}");
    let rule: Vec<&Value> = doc["checks"].as_array().unwrap().iter().filter(|c| c["code"] == "rule").collect();
    let found: Vec<(&str, &str)> = rule.iter().map(|c| (c["text"].as_str().unwrap(), c["level"].as_str().unwrap())).collect();
    assert!(found.iter().any(|(t, l)| t.starts_with("Walls are at most 8 m tall") && t.contains("tall is 12 m") && *l == "warning"), "{found:?}");
    assert!(rule.iter().any(|c| c["passed"] == true && c["text"] == "Walls are at most 100 m long"), "a passed rule is listed");
    assert!(found.iter().any(|(t, _)| t.contains("Rules file rules/bad.toml does not read") && t.contains("wall.heigth")), "{found:?}");
    assert_eq!(rule.iter().find(|c| c["wall"] == "tall").map(|c| c["at"].clone()), Some(json!([20.0, 0.0])), "Show can take the camera to the wall");
    // A rule at error level that is broken fails the checks.
    put(&dir, "rules/short.toml", "[[rule]]\nid = \"one\"\ntitle = \"Short walls\"\nmeasure = \"wall.length\"\nmax = 30\nlevel = \"error\"\ntext = \"Wall {id} runs {value} m\"\n");
    let (code, doc, _) = cli_run(&["checks", "run"], &dir, &env);
    assert_eq!(code, 3, "{doc}");
    assert!(doc["checks"].as_array().unwrap().iter().any(|c| c["text"] == "Wall tall runs 40 m"), "{doc}");
    let (_, doc, _) = cli_run(&["rules", "list"], &dir, &env);
    assert!(doc["measures"].as_array().unwrap().iter().any(|m| m["measure"] == "record.value"));
    assert_eq!(doc["unread"][0]["file"], "rules/bad.toml");
}

#[test]
fn a_race_rule_counts_what_each_race_has() {
    let (_s, dir, _env) = fixture("auto-rules-races");
    let r = rules::parse("r", ob_studio::automation::Origin::Mod, "[[rule]]\nid = \"laps\"\ntitle = \"One lap\"\nmeasure = \"race.checkpoints\"\nmin = 2\nlevel = \"error\"\ntext = \"Race {id} has {value}\"\n").unwrap();
    let map = map_of(&dir);
    let out = rules::run(&r, &rules::Inputs { map: &map, doc: &|_| None });
    assert_eq!((out[0].text.as_str(), out[0].race, out[0].ok), ("Race sprint has 0", Some(0), false));
}

#[test]
fn a_record_rule_reads_the_mods_overlay() {
    use ob_asset_format::records as rec;
    let field = rec::catalog("car").iter().find(|f| f.ty.is_float() && f.key.starts_with("mass")).expect("a mass field").key.clone();
    let overlay = format!(
        "schema = \"ob.record-overlay/1.0\"\nkind = \"car\"\n\n[[set]]\nrecord = \"350Z\"\nfield = \"{field}\"\nvalue = 3.5\n\n[[set]]\nrecord = \"GTR\"\nfield = \"{field}\"\nvalue = 1.5\n"
    );
    let rule = |extra: &str| {
        rules::parse("r", ob_studio::automation::Origin::Mod, &format!("[[rule]]\nid = \"mass\"\ntitle = \"Mass\"\nmeasure = \"record.value\"\nkind = \"car\"\n{extra}")).unwrap()
    };
    let map = MapMod::default();
    let docs = |n: &str| (n == "records/car.toml").then(|| overlay.clone());
    let run = |r: &[rules::Rule]| rules::run(r, &rules::Inputs { map: &map, doc: &docs });
    let out = run(&rule("field = \"mass*\"\nmax = 2.0\n"));
    assert_eq!(out.len(), 1, "{out:?}");
    assert!(!out[0].ok && out[0].text.contains(&format!("car:350Z.{field} is 3.5")), "{:?}", out[0]);
    // Another field is not looked at; a value in range passes.
    assert!(run(&rule("field = \"gear.*\"\nmax = 2.0\n"))[0].ok);
    assert!(run(&rule("max = 9.0\n"))[0].ok);
    // A file that does not read gives no values, never a panic.
    let broken = |_: &str| Some("not toml [".to_string());
    assert!(rules::run(&rule("max = 1.0\n"), &rules::Inputs { map: &map, doc: &broken })[0].ok);
    assert!(rules::parse("r", ob_studio::automation::Origin::Mod, "[[rule]]\nid = \"a\"\ntitle = \"x\"\nmeasure = \"record.value\"\nmax = 1\n").unwrap_err().contains("kind"));
}

// ---- script lines -------------------------------------------------------------------------------------------------

#[test]
fn a_step_is_a_command_line_and_the_line_runs_as_one_step_elsewhere() {
    let (_s, dir, env) = fixture("auto-script-a");
    let (code, doc, err) = cli_run(&["race", "set", "--race", "sprint", "--name", "Dock dash, \"fast\"", "--laps", "1"], &dir, &env);
    assert_eq!(code, 0, "{doc} {err}");
    let (_, doc, _) = cli_run(&["history", "show", "--script"], &dir, &env);
    let line = doc["steps"][0]["script"].as_str().unwrap().to_string();
    assert!(line.starts_with("overbright-studio-cli race set "), "{line}");
    // Run in another mod with the same race: one step, the same edit.
    let (_s2, other, env2) = fixture("auto-script-b");
    let (code, doc, err) = cli_run(&["script", "run", "--line", &line], &other, &env2);
    assert_eq!(code, 0, "{doc} {err}");
    assert_eq!(doc["outcome"], "made");
    assert_eq!(labels(&other).len(), 1);
    assert_eq!(map_of(&other).races[0].name, "Dock dash, \"fast\"");
    assert_eq!(map_of(&other), map_of(&dir), "the same edit gives the same mod");
    // The run line is itself recorded, so it can be copied again.
    let (_, doc, _) = cli_run(&["history", "show", "--script"], &other, &env2);
    assert!(doc["steps"][0]["script"].as_str().unwrap().contains("race set"), "{doc}");
    // Only an edit runs, and only on this mod.
    let (code, doc, _) = cli_run(&["script", "run", "--line", "pack export --to /tmp/x"], &other, &env2);
    assert_eq!((code, doc["error"]["reason"].as_str()), (2, Some("not_an_edit")));
    let (code, doc, _) = cli_run(&["script", "run", "--line", "script run --line 'race delete --race sprint'"], &other, &env2);
    assert_eq!((code, doc["error"]["reason"].as_str()), (2, Some("not_an_edit")));
    let (code, doc, _) = cli_run(&["script", "run", "--line", "pack put --file /etc/hostname"], &other, &env2);
    assert_eq!((code, doc["error"]["reason"].as_str()), (2, Some("outside_the_mod")), "{doc}");
    assert_eq!(labels(&other).len(), 1);
    // A dry run shows the edit and writes nothing.
    let (code, doc, _) = cli_run(&["script", "run", "--line", "race delete --race sprint", "--dry-run"], &other, &env2);
    assert_eq!((code, doc["outcome"].as_str()), (0, Some("dry_run")));
    assert_eq!(map_of(&other).races.len(), 1);
}

#[test]
fn an_edit_made_in_the_window_has_a_line_too() {
    use ob_map::tools::map::ops::Op;
    use ob_studio::session::MapSession;
    let (_s, dir, _env) = fixture("auto-script-window");
    let edir = dir.join(store::EDITOR_DIR);
    let h = History::open(&dir, &edir, ob_studio::MOD_DOCS, "window", std::sync::Arc::new(disk::Real)).unwrap();
    let mut s = MapSession::new("L4RA", "docks", map_of(&dir), World::default());
    s.keep_in(h);
    s.run(Op::SetLaps { race: "sprint".into(), laps: 1 }).ok();
    s.run(Op::RenameRace { race: "sprint".into(), name: "Quick".into() }).unwrap();
    let mv = Op::from_json(r#"{"op":"move_point","race":"sprint","point":{"part":"start","index":0},"position":[1.0,2.0,0.0]}"#).unwrap();
    s.run(mv).unwrap();
    drop(s);
    let lines = script::read(&edir);
    let rename = lines.values().find(|w| w.starts_with(&["race".to_string(), "set".to_string()])).expect("a rename line");
    assert!(rename.contains(&"Quick".to_string()), "{rename:?}");
    let mv_line = lines.values().last().unwrap();
    assert_eq!(&mv_line[..2], ["edit", "group"], "a move of a point has no verb of its own: the group carries it, {mv_line:?}");
    // The group line reads back as the same edit on the same mod.
    let (_s2, other, env2) = fixture("auto-script-window-b");
    let text = script::display(mv_line, &other);
    let (code, doc, err) = cli_run(&["script", "run", "--line", &text], &other, &env2);
    assert_eq!(code, 0, "{doc} {err} {text}");
    assert_eq!(map_of(&other).races[0].start.unwrap().position.truncate(), Vec2::new(1.0, 2.0));
}

#[test]
fn the_registry_has_every_command_with_a_kind_that_says_who_may_run_it() {
    for (name, kind) in [
        ("tools.list", "read"),
        ("tools.run", "run"),
        ("forms.list", "read"),
        ("forms.show", "read"),
        ("forms.check", "read"),
        ("forms.apply", "edit"),
        ("templates.list", "read"),
        ("templates.show", "read"),
        ("templates.apply", "edit"),
        ("rules.list", "read"),
        ("script.run", "edit"),
    ] {
        assert_eq!(ob_studio::registry::command(name).map(|c| c.kind.word()), Some(kind), "{name}");
    }
    let _ = (forms::BUILTIN, templates::BUILTIN);
}
