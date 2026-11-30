//! The map editor hosted as World and Races: drawn at the review sizes with the shell's clip and overlap check
//! and the editor's own toolbar check, the editor's keys reaching it, and going into and out of World by keyboard
//! and pad.

use glam::Vec2;
use ob_look::legends::InputKind;

use super::Studio;
use super::address::Address;
use super::matrix;
use super::nav::{Area, Pad};
use super::shot::{frames, raw_input};
use super::workspace::Workspace;
use crate::editor::app::App;
use crate::editor::{menu, state::Mode};
use crate::testkit::Scratch;
use ob_map::tools::map::format::{CustomRace, RaceKind};
use ob_assets::world::World;

pub(super) fn editor(s: &Studio, sc: &Scratch) -> App {
    App::new_in(s.ctx.clone(), sc.path().join("game"), sc.path().join("maps"), Box::new(|_, _| Ok(World::default())))
}

/// A mods folder with "Harbour edits" holding one race, and Studio on it with the editor attached.
pub(super) fn studio(sc: &Scratch) -> Studio {
    let maps = sc.path().join("maps");
    std::fs::create_dir_all(&maps).unwrap();
    {
        let mut a = App::new(sc.path().join("game"), maps.clone(), Box::new(|_, _| Ok(World::default())));
        a.new_mod("harbour-edits", "Harbour edits", "L4RA").unwrap();
        let st = a.state.as_mut().unwrap();
        let mut r = CustomRace::new("sprint", 1, RaceKind::Sprint);
        r.name = "Casino sprint".into();
        r.checkpoints = vec![Vec2::ZERO, Vec2::X * 100.0];
        st.session.map.races.push(r);
        crate::editor::commit(st, "New race");
        assert!(a.close_requested());
    }
    let mut s = Studio::new(maps, Some("harbour-edits"));
    let e = editor(&s, sc);
    s.attach_editor(e);
    s
}

fn key(k: egui::Key, ctrl: bool) -> egui::Event {
    egui::Event::Key {
        key: k,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: if ctrl { egui::Modifiers::COMMAND } else { egui::Modifiers::NONE },
    }
}

fn press(s: &mut Studio, size: (u32, u32), events: Vec<egui::Event>) {
    s.frame(raw_input(size, 1.0, 0, events));
}

/// World and Races drawn through the screenshot-matrix kit: six sizes, the mouse, the keys and the pad.
#[test]
fn world_hosts_the_map_editor_at_every_review_size() {
    for ws in [Workspace::World, Workspace::Races] {
        let mut scratches = Vec::new();
        let mut n = 0;
        let drawn = matrix::page(
            &format!("{ws:?}"),
            3,
            |size, input| {
                n += 1;
                let sc = Scratch::new(&format!("studio-world-{}-{ws:?}-{input:?}-{n}", size.label()));
                let mut s = studio(&sc);
                scratches.push(sc);
                s.nav.workspace = ws;
                s
            },
            |s, l, size, _| {
                let mut bad = vec![];
                if !s.editing() {
                    bad.push("the editor did not open the mod".to_string());
                    return bad;
                }
                bad.extend(l.problems());
                let app = &s.editor.as_ref().unwrap().app;
                if !app.untaken.is_empty() {
                    bad.push(format!("untaken: {:?}", app.untaken));
                }
                // The editor's toolbar fits the toolbar row; its view lies in Studio's view.
                let fit = menu::toolbar_fit(&s.ctx).expect("the editor's toolbar was laid out");
                bad.extend(fit.problems());
                if !l.toolbar.unwrap().expand(1.0).contains_rect(fit.bar) {
                    bad.push(format!("toolbar {:?} outside its row", fit.bar));
                }
                if !l.view.expand(1.0).contains_rect(app.view_rect) {
                    bad.push(format!("{:?} outside {:?}", app.view_rect, l.view));
                }
                if app.view_rect.width() < 400.0 || app.view_rect.height() < 200.0 {
                    bad.push(format!("the view is only {:?}", app.view_rect));
                }
                let mode = app.state.as_ref().unwrap().mode;
                if mode != if ws == Workspace::Races { Mode::Races } else { Mode::Props } {
                    bad.push(format!("mode {mode:?}"));
                }
                // The address bar names where the window is.
                let c = s.crumbs();
                if c[..3] != ["Harbour edits".to_string(), ws.name().to_string(), "L4RA".to_string()] {
                    bad.push(format!("crumbs {c:?} at {}", size.label()));
                }
                if ws == Workspace::Races
                    && (c.get(3).map(String::as_str) != Some("Casino sprint")
                        || s.address().to_string() != "ob://harbour-edits/race/harbour-edits:sprint")
                {
                    bad.push(format!("the race is not named: {c:?}"));
                }
                if !s.close_requested() {
                    bad.push("close is not offered".into());
                }
                bad
            },
        );
        assert!(drawn >= 12, "{ws:?}: {drawn}");
    }
}

#[test]
fn into_and_out_of_world_by_keyboard_and_pad() {
    let sc = Scratch::new("studio-world-nav");
    let size = (1280, 800);
    let mut s = studio(&sc);
    frames(&mut s, size, 1.0, 1);
    assert_eq!(s.nav.workspace, Workspace::Home);
    assert!(!s.editing());
    // Ctrl+2: World, the editor on the open mod.
    press(&mut s, size, vec![key(egui::Key::Num2, true)]);
    frames(&mut s, size, 1.0, 1);
    assert_eq!(s.nav.workspace, Workspace::World);
    assert!(s.editing());
    // Ctrl+Z is the editor's undo (the race made before).
    assert_eq!(s.editor.as_ref().unwrap().app.state.as_ref().unwrap().session.map.races.len(), 1);
    press(&mut s, size, vec![key(egui::Key::Z, true)]);
    assert!(s.editor.as_ref().unwrap().app.state.as_ref().unwrap().session.map.races.is_empty(), "undone");
    // The pad's Undo / Redo (Deck grips) too.
    s.pad(Pad::R4, InputKind::Deck);
    frames(&mut s, size, 1.0, 1);
    assert_eq!(s.editor.as_ref().unwrap().app.state.as_ref().unwrap().session.map.races.len(), 1, "redone");
    // A single letter is the editor's tool key (W: Move), not the shell's.
    s.nav.mouse();
    press(&mut s, size, vec![key(egui::Key::W, false)]);
    frames(&mut s, size, 1.0, 1);
    let app = &s.editor.as_ref().unwrap().app;
    let tool = menu::current_tool(app.state.as_ref().unwrap(), &app.panels.props.borrow(), &app.panels.races.borrow());
    assert_eq!(tool, menu::Tool::Move);
    // RB: Races, the race tools forward; areas step through the editor's docks.
    s.pad(Pad::RB, InputKind::Xbox);
    frames(&mut s, size, 1.0, 1);
    assert_eq!(s.nav.workspace, Workspace::Races);
    assert_eq!(s.editor.as_ref().unwrap().app.state.as_ref().unwrap().mode, Mode::Races);
    s.pad(Pad::RT, InputKind::Xbox);
    assert_ne!(s.nav.area, Area::View);
    // B never leaves the workspace; View goes back to World, Ctrl+1 out to Home.
    s.pad(Pad::B, InputKind::Xbox);
    s.pad(Pad::B, InputKind::Xbox);
    assert_eq!(s.nav.workspace, Workspace::Races);
    s.pad(Pad::View, InputKind::Xbox);
    assert_eq!(s.nav.workspace, Workspace::World);
    press(&mut s, size, vec![key(egui::Key::Num1, true)]);
    frames(&mut s, size, 1.0, 1);
    assert_eq!(s.nav.workspace, Workspace::Home);
    assert!(!s.editing());
    // An item's address goes into the workspace that shows it.
    s.go(&Address::parse("ob://harbour-edits/race/harbour-edits:sprint").unwrap()).unwrap();
    assert_eq!(s.nav.workspace, Workspace::Races);
    assert_eq!(s.editor.as_ref().unwrap().app.state.as_ref().unwrap().race, Some(0));
    assert!(s.go(&Address::parse("ob://harbour-edits/race/harbour-edits:nope").unwrap()).is_err());
    assert!(s.close_requested());
}

#[test]
fn ctrl_d_is_changes_inside_studio_and_duplicate_shows_no_key() {
    let sc = Scratch::new("studio-world-ctrl-d");
    // The editor in its own window: Duplicate is Ctrl+D.
    let own = App::new(sc.path().join("game"), sc.path().join("maps"), Box::new(|_, _| Ok(World::default())));
    assert_eq!(menu::duplicate_key(&own.ctx), "Ctrl+D");
    assert!(!menu::hosted(&own.ctx));
    // Hosted: one key, one meaning. Ctrl+D opens Changes; Duplicate (Edit, the prop menu) shows no key.
    let mut s = studio(&sc);
    assert!(menu::hosted(&s.ctx));
    assert_eq!(menu::duplicate_key(&s.ctx), "");
    let size = (1280, 800);
    s.go(&Address::view("harbour-edits", "@world")).unwrap();
    frames(&mut s, size, 1.0, 2);
    assert!(s.editing());
    s.editor.as_mut().unwrap().app.state.as_mut().unwrap().mode = Mode::Props;
    frames(&mut s, size, 1.0, 1);
    press(&mut s, size, vec![key(egui::Key::D, true)]);
    assert_eq!(s.nav.workspace, Workspace::Changes);
}

fn names(s: &Studio) -> Vec<String> {
    menu::toolbar_fit(&s.ctx).expect("toolbar laid out").items.into_iter().map(|i| i.0).collect()
}

fn ed(s: &mut Studio) -> &mut crate::editor::state::EditorState {
    s.editor.as_mut().unwrap().app.state.as_mut().unwrap()
}

#[test]
fn world_and_races_show_their_own_tools_layers_and_state() {
    use ob_studio::collision_view::Show;
    use crate::editor::state::Focus;
    let sc = Scratch::new("studio-world-races-distinct");
    let size = (1280, 800);
    let mut s = studio(&sc);
    s.nav.workspace = Workspace::World;
    frames(&mut s, size, 1.0, 3);
    // World: the props' side; no race tools, Test race or Simulate in the toolbar.
    assert_eq!(ed(&mut s).focus, Focus::World);
    assert_eq!(ed(&mut s).mode, Mode::Props);
    let world = names(&s);
    assert!(world.contains(&"Move".to_string()) && world.contains(&"Drive here".to_string()), "{world:?}");
    for gone in ["Checkpoint", "Start", "Finish", "Grid", "Test race", "Simulate"] {
        assert!(!world.contains(&gone.to_string()), "World shows {gone}: {world:?}");
    }
    assert_eq!(super::world::focus_of(Workspace::World), Focus::World);
    assert_eq!(s.editor_tabs().iter().map(|t| t.0).collect::<Vec<_>>().contains(&"browser"), true);
    assert!(!s.editor_tabs().iter().any(|t| t.0 == crate::editor::sim::TAB));
    assert!(!s.editor_tabs().iter().any(|t| t.0 == crate::editor::race_strip::TAB), "the Race tab is Races'");
    // World: a selection, the collision layer, the camera.
    ed(&mut s).selection = vec![];
    ed(&mut s).collision = Show::All;
    ed(&mut s).camera.position.x += 123.0;
    let world_cam = ed(&mut s).camera;
    // Races: the race side; race tools, Test race and Simulate; the props' tab out; its own layers.
    s.workspace(Workspace::Races);
    frames(&mut s, size, 1.0, 3);
    assert_eq!(ed(&mut s).focus, Focus::Races);
    assert_eq!(ed(&mut s).mode, Mode::Races);
    assert_eq!(ed(&mut s).race, Some(0));
    assert_eq!(ed(&mut s).collision, Show::Off, "the collision layer belongs to World");
    let races = names(&s);
    for shown in ["Checkpoint", "Start", "Finish", "Grid", "Test race", "Simulate"] {
        assert!(races.contains(&shown.to_string()), "Races lacks {shown}: {races:?}");
    }
    assert_ne!(world, races);
    assert!(!s.editor_tabs().iter().any(|t| t.0 == "browser"));
    assert!(s.editor_tabs().iter().any(|t| t.0 == crate::editor::sim::TAB));
    assert!(s.editor_tabs().iter().any(|t| t.0 == crate::editor::race_strip::TAB), "Races has the Race tab");
    assert!(!world.is_empty());
    // The race branch alone in the left panel's rail labels.
    let labels = crate::editor::tree::rail_labels(Some(ed(&mut s)));
    assert_eq!(labels, ["Mod".to_string(), "Races 1".to_string()]);
    ed(&mut s).point =
        Some(ob_map::tools::map::ops::RacePoint { part: ob_map::tools::map::ops::RacePart::Checkpoint, index: 1 });
    ed(&mut s).camera.position.x -= 77.0;
    let races_cam = ed(&mut s).camera;
    // Back in World: its own camera and layer come back, the race's point is not there.
    s.workspace(Workspace::World);
    frames(&mut s, size, 1.0, 3);
    assert_eq!(ed(&mut s).collision, Show::All);
    assert_eq!(ed(&mut s).camera.position, world_cam.position);
    assert_eq!(ed(&mut s).point, None);
    assert_eq!(crate::editor::tree::rail_labels(Some(ed(&mut s))), ["Mod".to_string(), "Props 0".to_string()]);
    s.workspace(Workspace::Races);
    frames(&mut s, size, 1.0, 3);
    assert_eq!(ed(&mut s).camera.position, races_cam.position);
    assert_eq!(
        ed(&mut s).point,
        Some(ob_map::tools::map::ops::RacePoint { part: ob_map::tools::map::ops::RacePart::Checkpoint, index: 1 })
    );
    assert!(s.close_requested());
}

/// The game's neighbourhoods: the one under the camera in the address bar and the status bar, and Find ▸ Places
/// goes to each.
#[test]
fn the_neighbourhood_under_the_camera_is_named_and_find_goes_to_each() {
    use super::inside::FindItem;
    use ob_menus::tools::map::assets::{GivenAssets, Place};
    let sc = Scratch::new("studio-world-places");
    let mut s = studio(&sc);
    s.nav.workspace = Workspace::World;
    frames(&mut s, (1920, 1080), 1.0, 2);
    let place = |name: &str, x: f32| Place { name: name.into(), lo: Vec2::new(x, -50.0), hi: Vec2::new(x + 100.0, 50.0) };
    {
        let st = s.editor.as_mut().unwrap().app.state.as_mut().unwrap();
        st.assets = Box::new(GivenAssets { places: vec![place("Beacon Hill", 0.0), place("City Core", 500.0)], ..Default::default() });
        st.camera.position = glam::Vec3::new(50.0, 0.0, 30.0);
    }
    assert_eq!(s.editor_crumbs(), ["L4RA", "Beacon Hill"]);
    let st = s.editor.as_ref().unwrap().app.state.as_ref().unwrap();
    assert_eq!(st.place_name().as_deref(), Some("Beacon Hill"));
    // Find lists them under PLACES; picking one sends the view there.
    s.find_text = "core".into();
    assert_eq!(s.find_items(), [FindItem::Hood(1)]);
    s.find_run(FindItem::Hood(1));
    let st = s.editor.as_ref().unwrap().app.state.as_ref().unwrap();
    assert_eq!(st.goal, Some(crate::editor::views::Goal::At(Vec2::new(550.0, 0.0))));
    // Outside every place: no name.
    let st = s.editor.as_mut().unwrap().app.state.as_mut().unwrap();
    st.camera.position = glam::Vec3::new(5000.0, 0.0, 30.0);
    assert_eq!(st.place_name(), None);
}

/// Findings in the open mod's issues: one with a spot (Show goes there), one without.
fn with_findings(s: &mut Studio) {
    let st = s.editor.as_mut().unwrap().app.state.as_mut().unwrap();
    st.session.issues = vec![
        ob_studio::session::Issue::at(
            ob_studio::session::Level::Warning,
            "The added prop XO_Cone (cone-1) floats 4.0 m above the ground, a long line that goes on for the whole dock".into(),
            None,
            Some(glam::Vec3::new(300.0, 0.0, 0.0)),
        ),
        ob_studio::session::Issue::at(ob_studio::session::Level::Info, "Nothing to show here".into(), None, None),
    ];
}

/// Where the text `word` was drawn: its centre.
fn drawn_at(out: &egui::FullOutput, word: &str) -> Option<egui::Pos2> {
    fn walk(s: &egui::Shape, word: &str) -> Option<egui::Pos2> {
        match s {
            egui::Shape::Text(t) if t.galley.text() == word => Some(t.pos + t.galley.rect.center().to_vec2()),
            egui::Shape::Vec(list) => list.iter().find_map(|s| walk(s, word)),
            _ => None,
        }
    }
    out.shapes.iter().find_map(|c| walk(&c.shape, word))
}

/// The Problems dock lists the findings with Show, as the Validation tab does; clicking it takes the camera there.
#[test]
fn the_problems_dock_shows_a_finding_like_validation_does() {
    let sc = Scratch::new("studio-problems-show");
    let mut s = studio(&sc);
    s.nav.workspace = Workspace::World;
    s.bottom_tab = super::shell::BottomTab::Problems;
    let size = (1280, 800);
    frames(&mut s, size, 1.0, 2);
    with_findings(&mut s);
    let (out, _) = frames(&mut s, size, 1.0, 2);
    let at = drawn_at(&out, super::words::SHOW).expect("Show is drawn");
    let before = s.editor.as_ref().unwrap().app.state.as_ref().unwrap().camera.position;
    let ev = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    s.frame(raw_input(size, 1.0, 0, vec![egui::Event::PointerMoved(at)]));
    s.frame(raw_input(size, 1.0, 0, vec![ev(true)]));
    s.frame(raw_input(size, 1.0, 0, vec![ev(false)]));
    let after = s.editor.as_ref().unwrap().app.state.as_ref().unwrap().camera.position;
    assert_ne!(before, after, "Show moved the camera to the finding");
    // Only the finding with a spot has Show.
    let (out, _) = frames(&mut s, size, 1.0, 1);
    fn count(s: &egui::Shape) -> usize {
        match s {
            egui::Shape::Text(t) => usize::from(t.galley.text() == super::words::SHOW),
            egui::Shape::Vec(l) => l.iter().map(count).sum(),
            _ => 0,
        }
    }
    let n: usize = out.shapes.iter().map(|c| count(&c.shape)).sum();
    assert_eq!(n, 1);
}

/// The Problems dock with findings at the six review sizes, mouse, keys and pad: nothing leaves the dock.
#[test]
fn the_problems_dock_with_findings_fits_every_review_size() {
    let mut scratches = Vec::new();
    let mut n = 0;
    let drawn = matrix::page(
        "Problems with findings",
        3,
        |size, input| {
            n += 1;
            let sc = Scratch::new(&format!("studio-problems-{}-{input:?}-{n}", size.label()));
            let mut s = studio(&sc);
            scratches.push(sc);
            s.nav.workspace = Workspace::World;
            s.bottom_tab = super::shell::BottomTab::Problems;
            s
        },
        |s, l, size, _| {
            with_findings(s);
            let (out, l2) = frames(s, (size.w, size.h), matrix::scale_of(size), 2);
            let mut bad = l2.problems();
            let (Some(dock), Some(at)) = (l.bottom, drawn_at(&out, super::words::SHOW)) else { return bad };
            if !dock.expand(1.0).contains(at) {
                bad.push(format!("Show at {at:?} is outside the dock {dock:?} at {}", size.label()));
            }
            bad
        },
    );
    assert!(drawn >= 12, "{drawn}");
}

/// The Validation tab (the editor's tab in the bottom dock) with the race's own findings at the six review sizes:
/// its rows and Show buttons stay in the dock.
#[test]
fn the_validation_tab_with_findings_fits_every_review_size() {
    let mut scratches = Vec::new();
    let mut n = 0;
    let drawn = matrix::page(
        "Validation with findings",
        3,
        |size, input| {
            n += 1;
            let sc = Scratch::new(&format!("studio-validation-{}-{input:?}-{n}", size.label()));
            let mut s = studio(&sc);
            scratches.push(sc);
            s.nav.workspace = Workspace::World;
            s
        },
        |s, l, size, _| {
            s.bottom_tab = super::shell::BottomTab::Editor;
            s.editor_pick_tab("validation");
            // Two rails with a gap between their ends on a flat world: a finding with a place for Show.
            let st = s.editor.as_mut().unwrap().app.state.as_mut().unwrap();
            st.session.world = ob_assets::world::World::flat(600.0);
            let rail = |id: &str, a: f32, b: f32| ob_map::tools::map::format::CollisionEdit::Wall {
                id: id.into(),
                region: "L4RA".into(),
                from: glam::Vec3::new(a, 30.0, 0.0),
                to: glam::Vec3::new(b, 30.0, 0.0),
                height: 2.0,
                surface: 0,
            };
            st.session.map.collision = vec![rail("rail-a", 100.0, 110.0), rail("rail-b", 111.0, 120.0)];
            let (out, l2) = frames(s, (size.w, size.h), matrix::scale_of(size), 2);
            let mut bad = l2.problems();
            // A dock too short for a row (the smallest window folds it down to its tabs) draws no body.
            let Some(dock) = l.bottom.filter(|d| d.height() >= 90.0) else { return bad };
            match drawn_at(&out, super::words::SHOW) {
                None => {
                    fn t(s: &egui::Shape, v: &mut Vec<String>) {
                        match s {
                            egui::Shape::Text(x) => v.push(x.galley.text().to_string()),
                            egui::Shape::Vec(l) => l.iter().for_each(|s| t(s, v)),
                            _ => {}
                        }
                    }
                    let mut v = vec![];
                    out.shapes.iter().for_each(|c| t(&c.shape, &mut v));
                    bad.push(format!("no Show in the Validation tab at {}: {v:?}", size.label()))
                }
                Some(at) if !dock.expand(1.0).contains(at) => bad.push(format!("Show at {at:?} outside {dock:?}")),
                Some(_) => {}
            }
            bad
        },
    );
    assert!(drawn >= 12, "{drawn}");
}
