use glam::{Vec2, Vec3};

use ob_studio::runs::findings::{Kind, SHOWN};
use ob_studio::runs::fixtures::lines;

pub(crate) use ob_studio::runs::fixtures::race;
use ob_studio::runs::findings::{Context, RunFindings, run_findings};
use ob_studio::runs::record::Recording;

pub(crate) fn props() -> Vec<(String, Vec3)> {
    vec![("LAMP_POST (lamp1)".into(), Vec3::new(382.0, 3.0, 0.0))]
}

pub(crate) fn findings(rec: &Recording) -> RunFindings {
    let props = props();
    let road = |p: Vec2| p.y.abs();
    run_findings(rec, &Context { props: &props, road: Some(&road), backward: None })
}

/// Through the whole editor: two recorded runs loaded as `--sim a,b` give
/// the summary over both; the keyboard moves between its rows, each row
/// shows its run (the other seed's recording swapped in), time, car and spot,
/// and the Map centres there; Space on a row does not start the playback.
#[test]
fn the_summary_is_shown_and_walked_with_the_keyboard() {
    use crate::editor::app::App;
    use crate::editor::state::Mode;
    use crate::tools::map::assets::{GivenAssets, TrackInfo};
    use egui::{Event, Pos2, Rect};

    let dir = crate::testkit::Scratch::new("sim-summary");
    let mut files = Vec::new();
    for (seed, prop) in [(1, true), (2, false)] {
        let p = dir.path().join(format!("seed{seed}.run"));
        let text: String = lines(seed, prop, false).iter().map(|l| l.write() + "\n").collect();
        std::fs::write(&p, text).unwrap();
        files.push(p.display().to_string());
    }
    let mut a = App::new(dir.path().join("game"), dir.path().join("maps"), Box::new(|_, _| Ok(Default::default())));
    a.new_mod("r", "Races", "L4RA").unwrap();
    {
        let st = a.state.as_mut().unwrap();
        st.assets = Box::new(GivenAssets {
            tracks: vec![TrackInfo { number: 4001, name: "Test road".into(), modes: vec![], area: String::new() }],
            nets: [(4001, crate::editor::validate::tests::straight(false))].into(),
            ..Default::default()
        });
        st.session.map.races = vec![crate::editor::validate::tests::sprint(&[(20.0, 0.0), (380.0, 0.0)])];
        st.session.map.props.push(crate::tools::map::format::PropEdit::Add {
            id: "lamp1".into(),
            region: "L4RA".into(),
            solid: "LAMP_POST".into(),
            position: props()[0].1,
            rotation: glam::Mat3::IDENTITY,
        });
        st.race = Some(0);
        st.mode = Mode::Races;
        a.panels.viewport.set_look(st, "top");
    }
    a.tab = super::TAB;
    let frame = |a: &mut App, events: Vec<Event>| {
        let _ = a.frame(egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1600.0, 1000.0))),
            events,
            ..Default::default()
        });
    };
    let key = |k: egui::Key| {
        let e =
            |pressed| Event::Key { key: k, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
        vec![e(true), e(false)]
    };
    super::panel::load_recording(&a.ctx, &files.join(","));
    for _ in 0..3 {
        frame(&mut a, vec![]);
    }
    let sim = a.panels.sim.clone();
    {
        let s = sim.borrow();
        assert_eq!(s.batch.len(), 2);
        assert_eq!(s.list, super::panel::List::Summary, "a run with problems opens on them");
        assert_eq!(s.rec.header.as_ref().unwrap().seed, 2, "the last run is shown");
        assert!(s.row_ids.len() > 4, "rows drawn");
    }
    // The row before the prop crash's occurrence (seed 1 only) has the focus; Down moves to it.
    let k = {
        let s = sim.borrow();
        let mut k = 0;
        let mut at = None;
        for g in &s.groups {
            if matches!(g.kind, Kind::CrashProp(_)) {
                at = Some(k + 1);
            }
            k += 1 + g.items.len().min(SHOWN);
        }
        at.expect("a prop crash group")
    };
    let id = sim.borrow().row_ids[k - 1];
    a.ctx.memory_mut(|m| m.request_focus(id));
    frame(&mut a, vec![]);
    frame(&mut a, key(egui::Key::ArrowDown));
    frame(&mut a, vec![]);
    {
        let s = sim.borrow();
        assert_eq!(s.pick, Some(k));
        assert_eq!(s.rec.header.as_ref().unwrap().seed, 1, "the crash's own run is shown");
        assert!((s.play.time - 20.0).abs() < 0.3, "{}", s.play.time);
        assert_eq!(s.play.follow, Some(2));
        assert!(!s.play.playing);
    }
    let (centre, _, _) = super::panel::map_transform(&a.ctx).unwrap();
    assert!(centre.distance(Vec2::new(380.0, 0.0)) < 1.0, "the Map centres on the crash: {centre}");
    // Space on a row is the row's, not Play.
    frame(&mut a, key(egui::Key::Space));
    assert!(!sim.borrow().play.playing);
    // Up and Enter: the row above (the group's line) shows its first occurrence.
    frame(&mut a, key(egui::Key::ArrowUp));
    frame(&mut a, vec![]);
    assert_eq!(sim.borrow().pick, Some(k - 1));
    frame(&mut a, key(egui::Key::Enter));
    frame(&mut a, vec![]);
    assert_eq!(sim.borrow().pick, Some(k - 1));
}

/// A run that most racers drove against the route says so with the race's direction, and the fix next to it
/// switches the race as one undo step (the findings alone change nothing).
#[test]
fn a_route_driven_against_the_direction_offers_the_switch() {
    use crate::editor::app::App;
    use crate::editor::state::Mode;
    use crate::tools::map::assets::{GivenAssets, TrackInfo};
    use egui::{Pos2, Rect};
    use ob_studio::runs::fixtures::against_lines;

    let dir = crate::testkit::Scratch::new("sim-against");
    let p = dir.path().join("a.run");
    let text: String = against_lines(1, 60, false).iter().map(|l| l.write() + "\n").collect();
    std::fs::write(&p, text).unwrap();
    let mut a = App::new(dir.path().join("game"), dir.path().join("maps"), Box::new(|_, _| Ok(Default::default())));
    a.new_mod("r", "Races", "L4RA").unwrap();
    {
        let st = a.state.as_mut().unwrap();
        st.assets = Box::new(GivenAssets {
            tracks: vec![TrackInfo { number: 4001, name: "Test road".into(), modes: vec![], area: String::new() }],
            nets: [(4001, crate::editor::validate::tests::straight(false))].into(),
            ..Default::default()
        });
        let mut r = crate::editor::validate::tests::sprint(&[(20.0, 0.0), (380.0, 0.0)]);
        r.id = "r".into();
        st.session.map.races = vec![r];
        crate::editor::undo::commit(st, "Races");
        st.race = Some(0);
        st.mode = Mode::Races;
    }
    a.tab = super::TAB;
    super::panel::load_recording(&a.ctx, &p.display().to_string());
    for _ in 0..3 {
        let _ = a.frame(egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1600.0, 1000.0))),
            ..Default::default()
        });
    }
    let sim = a.panels.sim.clone();
    let text = {
        let s = sim.borrow();
        s.groups.iter().find(|g| g.kind == Kind::AgainstRoute).expect("the route finding").items[0].text.clone()
    };
    assert_eq!(text, "2 of 3 racers drove against the route (Forward)");
    let st = a.state.as_mut().unwrap();
    assert!(!st.session.map.races[0].backward, "finding changed nothing");
    let (k, fix) = super::panel::direction_fix(st, &sim.borrow().rec).expect("the race is the mod's");
    assert_eq!(fix.label(), "Switch to Backward");
    crate::editor::validate::apply(st, k, &fix);
    assert!(st.session.map.races[0].backward);
    crate::editor::undo::undo(st);
    assert!(!st.session.map.races[0].backward, "one undo step");
}
