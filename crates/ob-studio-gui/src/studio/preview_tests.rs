//! The Changes preview: each kind of change gives the right ghost or route, a row that changes nothing gives none,
//! and the preview in World follows the mod through an undo. The drawing itself (the editor's box outline and
//! route line) is the selection's and the races' own; here the description it draws from is checked, and the strip
//! over the view through the review sizes.

use glam::{Mat3, Vec2, Vec3};
use ob_studio::changes::{From, Row, Value, map};

use super::Studio;
use super::address::Address;
use super::matrix;
use super::preview::{self, Change, Preview, Role};
use super::shot::frames;
use super::workspace::Workspace;
use crate::testkit::Scratch;
use ob_map::tools::map::format::{PropEdit, PropRef};

const KEY: &str = "L4RA/1407/XO_DOME_ROOF/-860.2:-297.1:12/0";

fn f3(a: f64, b: f64, c: f64) -> toml::Value {
    toml::Value::Array(vec![a.into(), b.into(), c.into()])
}

fn f2(a: f64, b: f64) -> toml::Value {
    toml::Value::Array(vec![a.into(), b.into()])
}

fn val(field: &str, from: From, game: Option<toml::Value>, yours: Option<toml::Value>, orig: Option<toml::Value>) -> Value {
    Value { field: field.into(), from, game, yours, original: orig }
}

fn placement(added: bool, key: &str, values: Vec<Value>) -> Row {
    Row { kind: map::PLACEMENT, key: key.into(), added, values }
}

fn moved(from: From, game: toml::Value) -> Row {
    placement(
        false,
        KEY,
        vec![val("position", from, Some(game), Some(f3(-842.4, -297.1, 12.0)), Some(f3(-860.2, -297.1, 12.0)))],
    )
}

#[test]
fn a_moved_prop_shows_the_original_where_it_stood() {
    let p = preview::of_row(&moved(From::Yours, f3(-842.4, -297.1, 12.0))).unwrap();
    let Preview::Prop { solid, change, stands, other, .. } = &p else { panic!("{p:?}") };
    assert_eq!((solid.as_str(), *change, other), ("XO_DOME_ROOF", Change::Moved, &None));
    assert_eq!(p.roles(), [Role::Original, Role::Yours]);
    assert_eq!(stands[0].at, Vec3::new(-860.2, -297.1, 12.0), "the key names where it stood");
    assert_eq!(stands[1].at, Vec3::new(-842.4, -297.1, 12.0));
}

#[test]
fn another_mods_version_is_drawn_where_it_wins() {
    let p = preview::of_row(&moved(From::Other("drift-park".into()), f3(-800.0, -297.1, 12.0))).unwrap();
    let Preview::Prop { stands, other, .. } = &p else { panic!() };
    assert_eq!(p.roles(), [Role::Original, Role::Yours, Role::Other]);
    assert_eq!(stands[2].at.x, -800.0);
    assert_eq!(other.as_deref(), Some("drift-park"));
}

#[test]
fn a_hidden_prop_is_a_ghost_where_it_stood_and_an_added_one_stands_alone() {
    let hidden = placement(false, KEY, vec![val("disabled", From::Yours, Some(true.into()), Some(true.into()), None)]);
    let p = preview::of_row(&hidden).unwrap();
    let Preview::Prop { change, stands, .. } = &p else { panic!() };
    assert_eq!(*change, Change::Hidden);
    assert_eq!(stands.iter().map(|s| (s.role, s.at)).collect::<Vec<_>>(), [(Role::Original, Vec3::new(-860.2, -297.1, 12.0))]);

    let added = placement(
        true,
        "L4RA/harbour-edits:p1",
        vec![
            val("solid", From::Yours, Some("XO_SIGN".into()), Some("XO_SIGN".into()), None),
            val("position", From::Yours, Some(f3(1.0, 2.0, 3.0)), Some(f3(1.0, 2.0, 3.0)), None),
            val("heading", From::Yours, Some(90.0.into()), Some(90.0.into()), None),
        ],
    );
    let p = preview::of_row(&added).unwrap();
    let Preview::Prop { solid, change, heading, stands, .. } = &p else { panic!() };
    assert_eq!((solid.as_str(), *change, *heading), ("XO_SIGN", Change::Added, Some(90.0)));
    assert_eq!(p.roles(), [Role::Yours], "an addition has no original");
}

#[test]
fn a_changed_races_route_is_drawn_against_the_original() {
    let pts = |v: &[(f64, f64)]| toml::Value::Array(v.iter().map(|(x, y)| f2(*x, *y)).collect());
    let row = |orig: Option<toml::Value>| Row {
        kind: map::RACE,
        key: "harbour-edits:sprint".into(),
        added: orig.is_none(),
        values: vec![val(
            "checkpoints",
            From::Yours,
            Some(pts(&[(0.0, 0.0), (50.0, 0.0), (90.0, 40.0)])),
            Some(pts(&[(0.0, 0.0), (50.0, 0.0), (90.0, 40.0)])),
            orig,
        )],
    };
    let p = preview::of_row(&row(Some(pts(&[(0.0, 0.0), (100.0, 0.0)])))).unwrap();
    let Preview::Route { routes, .. } = &p else { panic!() };
    assert_eq!(p.roles(), [Role::Original, Role::Yours]);
    assert_eq!((routes[0].points.len(), routes[1].points.len()), (2, 3));
    assert_eq!(routes[1].points[2], Vec2::new(90.0, 40.0));
    // A race of the mod's own has no original route.
    let p = preview::of_row(&row(None)).unwrap();
    assert_eq!(p.roles(), [Role::Yours]);
    // Another mod's route wins.
    let mut r = row(Some(pts(&[(0.0, 0.0), (100.0, 0.0)])));
    r.values[0].from = From::Other("drift-park".into());
    r.values[0].game = Some(pts(&[(0.0, 0.0), (10.0, 10.0)]));
    assert_eq!(preview::of_row(&r).unwrap().roles(), [Role::Original, Role::Yours, Role::Other]);
}

#[test]
fn a_row_that_changes_nothing_has_no_preview() {
    // Restated: yours is the original's.
    let same = placement(
        false,
        KEY,
        vec![val("position", From::Yours, Some(f3(-860.2, -297.1, 12.0)), Some(f3(-860.2, -297.1, 12.0)), Some(f3(-860.2, -297.1, 12.0)))],
    );
    assert!(!same.edited());
    assert_eq!(preview::of_row(&same), None);
    // Only the original's own value (an "All values" line of an item the mod leaves alone).
    let orig = placement(false, KEY, vec![val("position", From::Original, Some(f3(1.0, 1.0, 1.0)), None, Some(f3(1.0, 1.0, 1.0)))]);
    assert_eq!(preview::of_row(&orig), None);
    // A texture has its own thumbnails.
    let tex = Row { kind: ob_studio::changes::looks::TEXTURE, key: "world:0x1".into(), added: false, values: vec![val("image", From::Yours, None, Some("x".into()), None)] };
    assert_eq!(preview::of_row(&tex), None);
}

#[test]
fn the_key_names_the_placement() {
    let r = preview::prop_ref(KEY).unwrap();
    assert_eq!((r.region.as_str(), r.section, r.solid.as_str(), r.nth), ("L4RA", 1407, "XO_DOME_ROOF", 0));
    assert_eq!(r.at, Vec3::new(-860.2, -297.1, 12.0));
    assert_eq!(preview::prop_ref("L4RA/pack:id"), None, "an added prop has no original place");
    // A heading's rotation is the editor's own convention: forward is the matrix's first row.
    let rot = preview::rotation_of(90.0);
    assert!((rot.row(0) - Vec3::Y).length() < 1e-5);
    assert!((preview::rotation_of(0.0) - Mat3::IDENTITY).abs_diff_eq(Mat3::ZERO, 1e-6));
}

// ---- in the window ----------------------------------------------------------------------------------------------

fn dome(x: f32, to: f32) -> PropEdit {
    PropEdit::Move {
        target: PropRef { region: "L4RA".into(), section: 1407, solid: "XO_DOME_ROOF".into(), at: Vec3::new(x, -297.1, 12.0), nth: 0 },
        position: Vec3::new(to, -297.1, 12.0),
        rotation: Mat3::IDENTITY,
    }
}

fn shown(s: &Studio) -> Option<std::sync::Arc<Preview>> {
    preview::published(&s.ctx)
}

fn focus_item(s: &mut Studio, kind: &str, key: &str) {
    s.workspace(Workspace::Changes);
    assert!(s.changes.focus_item(kind, key), "{kind} {key} is a row");
}

fn show(s: &mut Studio) {
    let a = Address::parse(&s.changes.focused_address().unwrap()).unwrap();
    // The test world is empty: a prop's place is not found in it (the camera stays), the change is still drawn.
    let r = s.show_change(&a);
    assert!(r.is_ok() || a.to_string().contains("/placement/"), "{r:?}");
}

#[test]
fn show_draws_the_change_and_the_preview_follows_undo() {
    let sc = Scratch::new("studio-preview-undo");
    let mut s = super::world_tests::studio(&sc);
    let size = (1280, 800);
    s.go(&Address::view("harbour-edits", "@world")).unwrap();
    frames(&mut s, size, 1.0, 2);
    assert!(shown(&s).is_none(), "nothing is drawn until a Changes row is shown");
    // A move, committed as one step.
    {
        let st = s.editor.as_mut().unwrap().app.state.as_mut().unwrap();
        st.session.map.props.push(dome(-860.2, -842.4));
        crate::editor::commit(st, "Move a prop");
    }
    frames(&mut s, size, 1.0, 2);
    s.go(&Address::parse("ob://harbour-edits/@changes").unwrap()).unwrap();
    frames(&mut s, size, 1.0, 1);
    focus_item(&mut s, map::PLACEMENT, KEY);
    assert!(matches!(s.changes.focused_preview(), Some(Preview::Prop { change: Change::Moved, .. })));
    show(&mut s);
    assert_eq!(s.nav.workspace, Workspace::World);
    frames(&mut s, size, 1.0, 3);
    let p = shown(&s).expect("World draws the moved prop's ghost");
    assert_eq!(p.roles(), [Role::Original, Role::Yours]);
    // The strip over the view says what is drawn.
    let words = preview::strip_words(&p);
    assert!(words.starts_with("Moved prop: where it stood and where it is"), "{words}");
    // Undo in the view: the item no longer differs, the ghost goes; redo brings it back.
    {
        let st = s.editor.as_mut().unwrap().app.state.as_mut().unwrap();
        assert!(crate::editor::undo::undo(st));
    }
    frames(&mut s, size, 1.0, 3);
    assert!(shown(&s).is_none(), "an undone move has no ghost");
    {
        let st = s.editor.as_mut().unwrap().app.state.as_mut().unwrap();
        assert!(crate::editor::undo::redo(st));
    }
    frames(&mut s, size, 1.0, 3);
    assert_eq!(shown(&s).map(|p| p.roles()), Some(vec![Role::Original, Role::Yours]));
    // A moved-again prop redraws at its new place.
    {
        let st = s.editor.as_mut().unwrap().app.state.as_mut().unwrap();
        st.session.map.props[0] = dome(-860.2, -800.0);
        crate::editor::commit(st, "Move it again");
    }
    frames(&mut s, size, 1.0, 3);
    let p = shown(&s).unwrap();
    let Preview::Prop { stands, .. } = &*p else { panic!() };
    assert_eq!(stands[1].at.x, -800.0);
    // Hide lets go; leaving World shows nothing either.
    s.ghost_pin = None;
    frames(&mut s, size, 1.0, 2);
    assert!(shown(&s).is_none());
}

#[test]
fn a_race_row_shows_its_route_in_races() {
    let sc = Scratch::new("studio-preview-race");
    let mut s = super::world_tests::studio(&sc);
    let size = (1280, 800);
    s.go(&Address::view("harbour-edits", "@world")).unwrap();
    frames(&mut s, size, 1.0, 2);
    s.go(&Address::parse("ob://harbour-edits/@changes").unwrap()).unwrap();
    frames(&mut s, size, 1.0, 1);
    focus_item(&mut s, map::RACE, "harbour-edits:sprint");
    show(&mut s);
    assert_eq!(s.nav.workspace, Workspace::Races);
    frames(&mut s, size, 1.0, 3);
    let p = shown(&s).expect("Races draws the route");
    let Preview::Route { name, routes, .. } = &*p else { panic!("{p:?}") };
    assert_eq!(name, "Casino sprint");
    assert_eq!(routes[0].role, Role::Yours);
    assert_eq!(routes[0].points, [Vec2::ZERO, Vec2::new(100.0, 0.0)]);
    // Another workspace draws nothing of it.
    s.workspace(Workspace::Home);
    frames(&mut s, size, 1.0, 2);
    assert!(shown(&s).is_none());
}

#[test]
fn a_row_with_nothing_to_show_pins_nothing() {
    let sc = Scratch::new("studio-preview-none");
    let mut s = super::world_tests::studio(&sc);
    let size = (1280, 800);
    s.go(&Address::view("harbour-edits", "@world")).unwrap();
    frames(&mut s, size, 1.0, 2);
    s.ghost_pin = Some(("race".into(), "stale".into()));
    s.go(&Address::parse("ob://harbour-edits/@changes").unwrap()).unwrap();
    frames(&mut s, size, 1.0, 1);
    focus_item(&mut s, map::RACE, "harbour-edits:sprint");
    show(&mut s);
    assert_eq!(s.ghost_pin.as_ref().map(|p| p.1.as_str()), Some("harbour-edits:sprint"), "the last pin is replaced");
    // Show on the Home page's way into Changes again, but on a row without a preview: no pin is left.
    s.changes.mode = super::changes::Mode::ThisMod;
    s.workspace(Workspace::Changes);
    s.ghost_pin = Some(("race".into(), "old".into()));
    let a = Address::parse("ob://harbour-edits/placement/L4RA/1/NOPE/0:0:0/0").unwrap();
    let _ = s.show_change(&a);
    assert_eq!(s.ghost_pin, None);
}

#[test]
fn the_strip_and_the_ghost_draw_inside_the_view_at_every_size() {
    let mut keep = vec![];
    let mut n = 0;
    let drawn = matrix::page(
        "preview",
        3,
        |size, input| {
            n += 1;
            let sc = Scratch::new(&format!("studio-preview-{}-{input:?}-{n}", size.label()));
            let mut s = super::world_tests::studio(&sc);
            keep.push(sc);
            s.go(&Address::view("harbour-edits", "@world")).unwrap();
            frames(&mut s, (800, 600), 1.0, 2);
            s.go(&Address::parse("ob://harbour-edits/@changes").unwrap()).unwrap();
            frames(&mut s, (800, 600), 1.0, 1);
            s.changes.focus_item(map::RACE, "harbour-edits:sprint");
            let a = Address::parse(&s.changes.focused_address().unwrap()).unwrap();
            s.show_change(&a).unwrap();
            s
        },
        |s, l, _, _| {
            let mut bad = vec![];
            if shown(s).is_none() {
                bad.push("no preview published".into());
            }
            let app = &s.editor.as_ref().unwrap().app;
            if !l.view.expand(1.0).contains_rect(app.view_rect) {
                bad.push(format!("{:?} outside {:?}", app.view_rect, l.view));
            }
            bad
        },
    );
    assert!(drawn >= 12, "{drawn}");
}

#[test]
fn a_history_steps_route_is_drawn_before_against_after_and_kept() {
    let sc = Scratch::new("studio-preview-step");
    let mut s = super::world_tests::studio(&sc);
    let size = (1280, 800);
    s.go(&Address::view("harbour-edits", "@world")).unwrap();
    frames(&mut s, size, 1.0, 2);
    // A second step moves the race's second checkpoint.
    {
        let st = s.editor.as_mut().unwrap().app.state.as_mut().unwrap();
        st.session.map.races[0].checkpoints[1] = Vec2::new(100.0, 60.0);
        crate::editor::commit(st, "Move a checkpoint");
    }
    frames(&mut s, size, 1.0, 2);
    s.go(&Address::parse("ob://harbour-edits/@changes").unwrap()).unwrap();
    frames(&mut s, size, 1.0, 1);
    let last = s.changes.data().unwrap().steps.last().unwrap().seq;
    s.changes.set_mode(super::changes::Mode::Step(last));
    s.changes.focus = 0;
    assert_eq!(s.changes.focused_item(), Some((map::RACE.to_string(), "harbour-edits:sprint".to_string())));
    let p = s.changes.focused_preview().expect("the step changed the race");
    let Preview::Route { routes, .. } = &p else { panic!("{p:?}") };
    assert_eq!(p.roles(), [Role::Original, Role::Yours], "before against after");
    assert_eq!(routes[0].points[1], Vec2::new(100.0, 0.0));
    assert_eq!(routes[1].points[1], Vec2::new(100.0, 60.0));
    show(&mut s);
    frames(&mut s, size, 1.0, 3);
    assert_eq!(shown(&s).map(|p| p.roles()), Some(vec![Role::Original, Role::Yours]));
}
