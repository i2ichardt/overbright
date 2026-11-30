//! A mod's HUD layout on the command line (docs/modding/hud-layout.md): `hud show` lists it, `hud set` changes one
//! object's entry and `hud start` begins it from the native HUD, each change one step of the mod's history, as the
//! Studio HUD view makes them.

use std::sync::Arc;

use ob_assets::hud_layout::{self, HudLayout};
use serde_json::{Value, json};

use super::{Done, Env, FAILED, Mod, NO_GAME, OK, USAGE, args, fail, game_root};
use crate::history::{History, disk};
use crate::hud::{self, Edit};

pub(super) fn run(name: &str, line: &args::Line, env: &Env, m: &Mod) -> Done {
    let r = match name {
        "hud.show" => show(m),
        "hud.art" => art(line, env, m),
        "hud.start" => start(line, env, m),
        _ => set(line, env, m),
    };
    match r {
        Ok(d) | Err(d) => d,
    }
}

fn open_read(m: &Mod) -> Result<History, Done> {
    History::open_read(&m.dir, &m.edir, &crate::mod_docs(&m.dir), Arc::new(disk::Real))
        .map_err(|e| fail(FAILED, format!("{}: {e}", m.dir.display())))
}

fn open_write(m: &Mod, author: &str) -> Result<History, Done> {
    History::open(&m.dir, &m.edir, &crate::mod_docs(&m.dir), author, Arc::new(disk::Real))
        .map_err(|e| fail(FAILED, format!("{}: {e}", m.dir.display())))
}

fn layout_of(h: &History) -> Result<HudLayout, Done> {
    hud::read(h.doc(hud::FILE)).map_err(|e| fail(FAILED, format!("{} does not read: {e}", hud::FILE)))
}

fn show(m: &Mod) -> Result<Done, Done> {
    let l = layout_of(&open_read(m)?)?;
    let mut text = Vec::new();
    let mut objects = Vec::new();
    for (package, entries) in &l.objects {
        for (id, a) in entries {
            let key = format!("{package}/0x{id:08X}");
            let mut parts = Vec::new();
            if a.dx != 0.0 || a.dy != 0.0 {
                parts.push(format!("offset {}, {}", a.dx, a.dy));
            }
            if a.scale != 1.0 {
                parts.push(format!("scale {}", a.scale));
            }
            if a.hidden {
                parts.push("hidden".to_string());
            }
            if let Some(w) = a.anchor.map(hud_layout::anchor_word) {
                parts.push(format!("anchor {w}"));
            }
            text.push(format!("{key}: {}", if parts.is_empty() { "native".to_string() } else { parts.join(", ") }));
            objects.push(json!({
                "key": key, "dx": a.dx, "dy": a.dy, "scale": a.scale, "hidden": a.hidden,
                "anchor": a.anchor.map(hud_layout::anchor_word),
            }));
        }
    }
    if text.is_empty() {
        text.push("The mod has no HUD layout: the HUD is the original's.".into());
    }
    Ok(Done { code: OK, doc: json!({ "count": objects.len(), "objects": objects }), text })
}

/// `hud art`: the UI textures and fonts the mod's folder replaces, each with what the game does with it.
fn art(line: &args::Line, env: &Env, m: &Mod) -> Result<Done, Done> {
    let root = game_root(line, env)?;
    let assets = ob_assets::frontend::assets::Assets::load(&root)
        .map_err(|e| fail(NO_GAME, format!("the game's front end does not load: {e:#}")))?;
    let language = ob_assets::game_assets::text_language();
    let items = ob_assets::mod_packs::ui_art::scan(&m.dir, &assets, language, &mut Default::default(), "this mod");
    let text: Vec<String> = if items.is_empty() {
        vec!["The mod replaces no UI texture or font: the front end and the HUD are the original's.".into()]
    } else {
        items.iter().map(|i| i.line()).collect()
    };
    let list: Vec<Value> = items
        .iter()
        .map(|i| {
            json!({
                "kind": match i.kind { ob_assets::mod_packs::ui_art::Kind::Texture => "texture", _ => "font" },
                "name": i.name,
                "file": i.file.strip_prefix(&m.dir).unwrap_or(&i.file).display().to_string(),
                "state": i.line().split_once(": ").map_or("", |x| x.1),
            })
        })
        .collect();
    Ok(Done { code: OK, doc: json!({ "count": list.len(), "items": list }), text })
}

fn start(line: &args::Line, env: &Env, m: &Mod) -> Result<Done, Done> {
    let mut h = open_write(m, &env.author.borrow())?;
    if h.doc(hud::FILE).is_some() {
        return Err(fail(FAILED, format!("{} exists already; `hud start` never writes over it", hud::FILE)));
    }
    let root = game_root(line, env)?;
    let assets = ob_assets::frontend::assets::Assets::load(&root)
        .map_err(|e| fail(NO_GAME, format!("the game's HUD does not load: {e}")))?;
    let packages: Vec<_> = hud_layout::HUD_PACKAGES.iter().filter_map(|n| assets.package(n)).collect();
    if packages.is_empty() {
        return Err(fail(NO_GAME, "the game has no HUD packages".to_string()));
    }
    let text = hud_layout::native_template(packages.iter().copied());
    if line.switch("dry-run") {
        return Ok(Done {
            code: OK,
            doc: json!({ "outcome": "dry_run" }),
            text: vec!["Dry run, nothing written: the native layout would be started".into()],
        });
    }
    match hud::start_from_native(&mut h, &env.author.borrow(), &text) {
        Ok(true) => Ok(Done { code: OK, doc: json!({ "outcome": "made" }), text: vec!["started the HUD layout".into()] }),
        Ok(false) => Err(fail(FAILED, "nothing started".to_string())),
        Err(e) => Err(fail(FAILED, format!("{e:#}"))),
    }
}

fn number(line: &args::Line, key: &str) -> Result<Option<f32>, Done> {
    match line.args.get(key) {
        None => Ok(None),
        Some(v) => match v.as_f64() {
            Some(f) if f.is_finite() => Ok(Some(f as f32)),
            _ => Err(fail(USAGE, format!("--{key}: not a number"))),
        },
    }
}

fn set(line: &args::Line, env: &Env, m: &Mod) -> Result<Done, Done> {
    let package = line.args.get("package").and_then(Value::as_str).unwrap_or_default().trim_end_matches(".fng");
    let key = format!("{package}/{}", line.args.get("object").and_then(Value::as_str).unwrap_or_default());
    let (package, guid) = hud_layout::parse_key(&key).map_err(|e| fail(USAGE, format!("--package / --object: {e}")))?;
    let mut edits = Vec::new();
    if line.args.get("reset").and_then(Value::as_bool).unwrap_or(false) {
        edits.push(Edit::Reset);
    }
    if let Some(v) = number(line, "dx")? {
        edits.push(Edit::Dx(v));
    }
    if let Some(v) = number(line, "dy")? {
        edits.push(Edit::Dy(v));
    }
    if let Some(v) = number(line, "scale")? {
        if !(hud_layout::SCALE_RANGE.0..=hud_layout::SCALE_RANGE.1).contains(&v) {
            return Err(fail(USAGE, "--scale: must be within 0.05 to 20".to_string()));
        }
        edits.push(Edit::Scale(v));
    }
    if let Some(v) = line.args.get("hidden").and_then(Value::as_bool) {
        edits.push(Edit::Hidden(v));
    }
    if let Some(w) = line.args.get("anchor").and_then(Value::as_str) {
        let a = if w == "none" { None } else { Some(hud_layout::parse_anchor(w).map_err(|e| fail(USAGE, e))?) };
        edits.push(Edit::Anchor(a));
    }
    if edits.is_empty() {
        return Err(fail(USAGE, "nothing to change: give --dx, --dy, --scale, --hidden, --anchor or --reset".to_string()));
    }
    for (name, v) in [("dx", number(line, "dx")?), ("dy", number(line, "dy")?)] {
        if v.is_some_and(|v| v.abs() > hud_layout::MAX_OFFSET) {
            return Err(fail(USAGE, format!("--{name}: must be within ±{}", hud_layout::MAX_OFFSET)));
        }
    }
    let mut h = if line.switch("dry-run") { open_read(m)? } else { open_write(m, &env.author.borrow())? };
    let mut l = layout_of(&h)?;
    let mut changed = false;
    for e in edits.iter().copied() {
        changed |= hud::apply(&mut l, &package, guid, e);
    }
    let doc = json!({ "key": key, "changed": changed });
    if line.switch("dry-run") {
        let w = if changed { "would change" } else { "would change nothing" };
        return Ok(Done { code: OK, doc, text: vec![format!("Dry run, nothing written: {key} {w}")] });
    }
    if !changed {
        return Ok(Done { code: OK, doc, text: vec![format!("{key}: unchanged")] });
    }
    match hud::commit(&mut h, &env.author.borrow(), &edits[0].label(), &l) {
        Ok(_) => Ok(Done { code: OK, doc, text: vec![format!("{key}: changed")] }),
        Err(e) => Err(fail(FAILED, format!("{e:#}"))),
    }
}
