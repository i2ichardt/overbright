use glam::{Vec2, Vec3};

pub(crate) use crate::runs::fixtures::race;
use super::*;

pub(crate) fn props() -> Vec<(String, Vec3)> {
    vec![("LAMP_POST (lamp1)".into(), Vec3::new(382.0, 3.0, 0.0))]
}

pub(crate) fn findings(rec: &Recording) -> RunFindings {
    let props = props();
    let road = |p: Vec2| p.y.abs();
    run_findings(rec, &Context { props: &props, road: Some(&road), backward: None })
}

#[test]
fn one_run_says_what_went_wrong_and_where() {
    let rec = race(1, true, false);
    let groups = summarize(&[findings(&rec)]);
    let texts: Vec<&str> = groups.iter().map(|g| g.text.as_str()).collect();
    assert!(texts.contains(&"Stuck before checkpoint 3: 1 car"), "{texts:?}");
    assert!(texts.contains(&"Crashed into prop LAMP_POST (lamp1) before checkpoint 2: 1 car"), "{texts:?}");
    assert!(texts.contains(&"Missed checkpoint 2: 1 car"), "{texts:?}");
    assert!(texts.contains(&"Missed checkpoint 3: 1 car"), "{texts:?}");
    assert!(texts.contains(&"Left the base track's roads before checkpoint 1: 1 car"), "{texts:?}");
    assert_eq!(texts.last(), Some(&"Finish spread: 8.0 s; 1 did not finish"));

    let stuck = groups.iter().find(|g| g.kind == Kind::Stuck).unwrap();
    let s = &stuck.items[0];
    // Stopped at 10 s, never moved again until the end at 60 s.
    assert_eq!(item_text(s, 1), "Civic: 50 s, never moved again at 0:14.0");
    assert_eq!((s.car, s.at.map(|p| p.x)), (1, Some(200.0)));

    let crash = groups.iter().find(|g| matches!(g.kind, Kind::CrashProp(_))).unwrap();
    assert_eq!(item_text(&crash.items[0], 1), "Golf: 36 km/h lost at 0:20.0");
    assert!((crash.items[0].time - 20.0).abs() < 1e-4);

    let missed = groups.iter().find(|g| g.kind == Kind::Missed && g.checkpoint == 2).unwrap();
    assert_eq!(missed.items[0].text, "Golf: passed over it at 0:25.0");
    let never = groups.iter().find(|g| g.kind == Kind::Missed && g.checkpoint == 3).unwrap();
    assert_eq!(never.items[0].text, "Civic: never reached it");

    let off = groups.iter().find(|g| g.kind == Kind::OffRoad).unwrap();
    assert_eq!(off.items[0].text, "Your slot (AI): 40 m off for 4 s");
    assert!(off.items[0].at.is_some_and(|p| p.y == 40.0));
    // Every finding has a place to show.
    assert!(groups.iter().flat_map(|g| &g.items).all(|f| f.at.is_some()));
}

#[test]
fn a_crash_away_from_props_and_cars_is_a_wall_and_one_at_the_grid_is_start_trouble() {
    let rec = race(1, false, true);
    let groups = summarize(&[findings(&rec)]);
    assert_eq!(groups[0].kind, Kind::Start, "start trouble first");
    assert_eq!(groups[0].items[0].text, "Golf: crashed 1.5 s after the green");
    // Racer 2's grid spot is 20 m behind the player's: within 5.5 m of nobody.
    assert!(groups.iter().any(|g| g.kind == Kind::CrashWall));
    assert!(!groups.iter().any(|g| matches!(g.kind, Kind::CrashProp(_))));
}

#[test]
fn several_runs_count_how_often_each_problem_happened() {
    let runs = [findings(&race(1, true, false)), findings(&race(2, false, false)), findings(&race(3, false, false))];
    let groups = summarize(&runs);
    let text = |k: &Kind, cp: u32| groups.iter().find(|g| &g.kind == k && g.checkpoint == cp).map(|g| g.text.clone());
    assert_eq!(text(&Kind::Stuck, 3).as_deref(), Some("Stuck before checkpoint 3: 3 of 3 runs, 3 times"));
    let prop = Kind::CrashProp("LAMP_POST (lamp1)".into());
    assert_eq!(
        text(&prop, 2).as_deref(),
        Some("Crashed into prop LAMP_POST (lamp1) before checkpoint 2: 1 of 3 runs, once")
    );
    assert_eq!(text(&Kind::Spread, 0).as_deref(), Some("Finish spread: 8.0 s; did not finish in 3 of 3 runs"));
    // The most frequent first; the occurrences by seed, each saying its seed.
    assert!(groups[0].runs == 3);
    let stuck = groups.iter().find(|g| g.kind == Kind::Stuck).unwrap();
    assert_eq!(stuck.items.iter().map(|f| f.seed).collect::<Vec<_>>(), vec![1, 2, 3]);
    assert!(item_text(&stuck.items[1], 3).starts_with("Seed 2, Civic: "));
}

fn against_route(rec: &Recording, backward: Option<bool>) -> RunFindings {
    run_findings(rec, &Context { props: &[], road: None, backward })
}

#[test]
fn most_racers_driving_against_the_route_is_one_finding_that_names_the_direction() {
    use crate::runs::fixtures::against;
    let groups = summarize(&[against_route(&against(1, 60, false), Some(false))]);
    let g = groups.iter().find(|g| g.kind == Kind::AgainstRoute).expect("the route finding");
    assert_eq!(g.text, "Route driven against the base track's direction: 1 car");
    assert_eq!(g.items[0].text, "2 of 3 racers drove against the route (Forward)");
    assert!((g.items[0].time - 6.0).abs() < 1e-4);
    assert_eq!(g.items[0].at.map(|p| p.x.round()), Some(-120.0 - 10.0));
    assert_eq!(groups[0].kind, Kind::AgainstRoute, "listed first");
    // The cars' own lines stay.
    assert!(groups.iter().any(|g| g.kind == Kind::WrongWay));
    // One car in three driving the wrong way is that car's trouble, not the route's.
    let mut one = against(1, 60, false);
    one.events.retain(|e| e.kind != EventKind::WrongWay || e.car == 1);
    assert!(!summarize(&[against_route(&one, None)]).iter().any(|g| g.kind == Kind::AgainstRoute));
    // A race driven fine has none.
    assert!(!summarize(&[findings(&race(1, true, false))]).iter().any(|g| g.kind == Kind::AgainstRoute));
}

#[test]
fn the_route_finding_counts_runs() {
    use crate::runs::fixtures::against;
    let runs = [
        against_route(&against(1, 60, true), Some(true)),
        against_route(&against(2, 60, false), Some(true)),
        against_route(&against(3, 60, false), Some(true)),
    ];
    let g = summarize(&runs).into_iter().find(|g| g.kind == Kind::AgainstRoute).unwrap();
    assert_eq!(g.text, "Route driven against the base track's direction: 3 of 3 runs, 3 times");
    assert_eq!(g.items[0].text, "3 of 3 racers drove against the route (Backward)");
}

/// The same runs give the same findings whatever rate the stream was written at (the places within a
/// frame's travel of one another).
#[test]
fn findings_are_the_same_at_every_rate() {
    use crate::runs::fixtures::against;
    let base = against_route(&against(1, 30, false), None);
    for hz in [60, 120, 200] {
        let f = against_route(&against(1, hz, false), None);
        assert_eq!(f.findings.len(), base.findings.len(), "{hz} Hz");
        for (a, b) in f.findings.iter().zip(&base.findings) {
            assert_eq!((&a.kind, a.checkpoint, a.car, &a.text), (&b.kind, b.checkpoint, b.car, &b.text), "{hz} Hz");
            assert_eq!(a.time.to_bits(), b.time.to_bits(), "{hz} Hz");
            let (pa, pb) = (a.at.unwrap(), b.at.unwrap());
            assert!(pa.distance(pb) < 1.0, "{hz} Hz: {pa} {pb}");
        }
        assert_eq!(summarize(&[f]).iter().map(|g| g.text.clone()).collect::<Vec<_>>(),
            summarize(&[base.clone()]).iter().map(|g| g.text.clone()).collect::<Vec<_>>());
    }
    // The hand-built race with a stuck car, a prop crash and a skipped checkpoint, too.
    let a = summarize(&[findings(&race(1, true, false))]);
    let b = summarize(&[findings(&race(1, true, false))]);
    assert_eq!(a, b);
}
