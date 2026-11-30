use ob_map::tools::map::format::MapMod;

use super::*;

/// Flat ground at height `z` over the whole world.
fn flat(z: f32) -> impl Fn(Vec3) -> Option<f32> {
    move |p: Vec3| (p.z >= z).then_some(z)
}

fn prop(added: bool, z: (f32, f32)) -> Prop {
    Prop {
        name: "XO_Cone".into(),
        added,
        at: Vec3::new(10.0, 20.0, z.0),
        was: None,
        section: 101,
        radius: 1.0,
        solid: 1,
        empty: false,
        index: 7,
        z,
    }
}

fn wall(id: &str, from: [f32; 3], to: [f32; 3], height: f32) -> Wall {
    Wall { id: id.into(), from: from.into(), to: to.into(), height }
}

/// One road along x at y = 0 from -50 to 50.
fn road(races: Vec<usize>) -> Road {
    Road { points: vec![Vec2::new(-50.0, 0.0), Vec2::new(0.0, 0.0), Vec2::new(50.0, 0.0)], races }
}

fn codes(c: &[Check]) -> Vec<&'static str> {
    c.iter().filter_map(|c| c.code).collect()
}

#[test]
fn a_prop_that_stands_on_the_ground_is_fine() {
    assert!(prop_checks(&prop(true, (0.0, 2.0)), &flat(0.0), Some((0.0, 10.0))).is_empty());
}

#[test]
fn a_floating_prop_is_found_and_selected() {
    let c = prop_checks(&prop(true, (4.0, 6.0)), &flat(0.0), Some((0.0, 10.0)));
    assert_eq!(codes(&c), ["prop_floating"]);
    assert_eq!(c[0].prop, Some(7), "Show selects the placement");
    assert_eq!(c[0].at, Some(Vec2::new(10.0, 20.0)));
    assert_eq!(c[0].level, Level::Warning);
    assert!(c[0].text.contains("4.0 m above the ground"), "{}", c[0].text);
}

#[test]
fn a_sunk_or_buried_prop_is_found() {
    let sunk = prop_checks(&prop(true, (-1.5, 2.5)), &flat(0.0), None);
    assert_eq!(codes(&sunk), ["prop_sunk"]);
    let buried = prop_checks(&prop(false, (-3.0, -1.0)), &flat(0.0), None);
    assert_eq!(codes(&buried), ["prop_buried"]);
    // A little sink (a cone's foot in the road) is fine.
    assert!(prop_checks(&prop(true, (-0.2, 2.0)), &flat(0.0), None).is_empty());
}

#[test]
fn a_prop_with_no_floor_is_named() {
    let none = |_: Vec3| None;
    let c = prop_checks(&prop(true, (0.0, 2.0)), &none, None);
    assert_eq!((codes(&c), c[0].level), (vec!["prop_no_ground"], Level::Info));
    // Ground only above it: it is underground.
    let above = |p: Vec3| (p.z > 100.0).then_some(50.0);
    let c = prop_checks(&prop(true, (0.0, 2.0)), &above, None);
    assert_eq!(codes(&c), ["prop_buried"]);
}

#[test]
fn an_odd_height_is_found_before_anything_else() {
    let c = prop_checks(&prop(true, (900.0, 902.0)), &flat(0.0), Some((0.0, 40.0)));
    assert_eq!(codes(&c), ["prop_odd_height"]);
    let nan = Prop { at: Vec3::NAN, ..prop(true, (0.0, 1.0)) };
    let c = prop_checks(&nan, &flat(0.0), None);
    assert_eq!((codes(&c), c[0].level), (vec!["prop_odd_height"], Level::Error));
}

#[test]
fn odd_wall_heights_are_found() {
    assert_eq!(codes(&wall_height_checks(&wall("w", [0.0; 3], [5.0, 0.0, 0.0], 0.1))), ["wall_odd_height"]);
    assert_eq!(codes(&wall_height_checks(&wall("w", [0.0; 3], [5.0, 0.0, 0.0], 80.0))), ["wall_odd_height"]);
    assert!(wall_height_checks(&wall("w", [0.0; 3], [5.0, 0.0, 0.0], 3.0)).is_empty());
}

#[test]
fn a_wall_across_a_road_is_found_and_an_error_for_a_race_on_it() {
    let names = vec!["Docks".to_string()];
    let w = wall("w1", [10.0, -6.0, 0.0], [10.0, 6.0, 0.0], 3.0);
    let c = across_road(&w, &[road(vec![0])], &flat(0.0), &names).unwrap();
    assert_eq!((c.level, c.code, c.wall.as_deref()), (Level::Error, Some("wall_across_road"), Some("w1")));
    assert!(c.text.contains("Docks"), "{}", c.text);
    assert_eq!(c.at, Some(Vec2::new(10.0, 0.0)));
    let c = across_road(&w, &[road(vec![])], &flat(0.0), &names).unwrap();
    assert_eq!(c.level, Level::Warning);
    // Beside the road, over it (cars pass under), or too low to matter: nothing.
    assert!(
        across_road(&wall("w", [10.0, 3.0, 0.0], [10.0, 12.0, 0.0], 3.0), &[road(vec![])], &flat(0.0), &names)
            .is_none()
    );
    assert!(
        across_road(&wall("w", [10.0, -6.0, 9.0], [10.0, 6.0, 9.0], 3.0), &[road(vec![])], &flat(0.0), &names)
            .is_none()
    );
    assert!(
        across_road(&wall("w", [10.0, -6.0, -5.0], [10.0, 6.0, -5.0], 3.0), &[road(vec![])], &flat(0.0), &names)
            .is_none()
    );
}

#[test]
fn a_gap_between_wall_ends_is_found_once() {
    let walls = vec![
        wall("a", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0], 2.0),
        wall("b", [11.0, 0.0, 0.0], [20.0, 0.0, 0.0], 2.0),
        wall("c", [40.0, 0.0, 0.0], [50.0, 0.0, 0.0], 2.0),
    ];
    let c: Vec<Check> = (0..walls.len()).flat_map(|i| gaps(i, &walls)).collect();
    assert_eq!(codes(&c), ["wall_gap"]);
    assert!(c[0].text.contains("1.0 m") && c[0].text.contains("too narrow"), "{}", c[0].text);
    assert_eq!(c[0].at, Some(Vec2::new(10.5, 0.0)));
}

#[test]
fn walls_that_touch_or_continue_have_no_gap() {
    let touch =
        vec![wall("a", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0], 2.0), wall("b", [10.0, 0.0, 0.0], [20.0, 0.0, 0.0], 2.0)];
    assert!(gaps(0, &touch).is_empty());
    // An end that rests on the middle of a third wall is closed: no gap to the near neighbour.
    let tee = vec![
        wall("a", [0.0, 0.0, 0.0], [10.0, 0.0, 0.0], 2.0),
        wall("b", [11.0, 1.0, 0.0], [11.0, 9.0, 0.0], 2.0),
        wall("c", [10.0, 0.0, 0.0], [12.0, 0.0, 0.0], 2.0),
    ];
    assert!(gaps(0, &tee).is_empty() && gaps(1, &tee).is_empty());
}

fn scene() -> Scene {
    Scene {
        props: vec![prop(true, (4.0, 6.0)), prop(true, (0.0, 2.0))],
        walls: vec![
            wall("w1", [10.0, -6.0, 0.0], [10.0, 6.0, 0.0], 3.0),
            wall("w2", [10.0, 8.0, 0.0], [10.0, 20.0, 0.0], 3.0),
        ],
        roads: vec![road(vec![0])],
        range: Some((0.0, 10.0)),
        races: vec!["Docks".into()],
    }
}

#[test]
fn a_run_finds_the_seeded_problems_and_ends_complete() {
    let r = run_all(scene(), &flat(0.0));
    assert!(r.complete);
    assert_eq!((r.done, r.total), (4, 4));
    let mut found = codes(&r.findings);
    found.sort_unstable();
    assert_eq!(found, ["prop_floating", "wall_across_road", "wall_gap"]);
    assert!(r.status().starts_with("Placement and collision: 3 found"), "{}", r.status());
    assert!(!r.status_check().ok);
}

#[test]
fn a_cancelled_run_says_partial_and_never_all_clear() {
    let mut run = Run::start(scene());
    assert!(run.step(&flat(0.0), 1), "one object checked, more to go");
    run.cancel();
    assert!(!run.step(&flat(0.0), 100), "a cancelled run takes no more");
    let r = run.report();
    assert!(!r.complete);
    assert_eq!((r.done, r.total), (1, 4));
    assert!(r.status().starts_with("PARTIAL: 1 of 4"), "{}", r.status());
    let c = r.status_check();
    assert!((c.ok, c.level, c.code) == (false, Level::Warning, Some("placement_partial")));
    // Even a partial run that found nothing does not call the rest fine.
    let mut run = Run::start(Scene { props: vec![prop(true, (0.0, 2.0)); 3], range: None, ..Scene::default() });
    run.step(&flat(0.0), 1);
    run.cancel();
    let s = run.report().status();
    assert!(s.starts_with("PARTIAL") && s.contains("no problem found so far") && !s.contains("all clear"), "{s}");
}

#[test]
fn a_clean_complete_run_is_all_clear_and_empty_says_nothing_to_check() {
    let clean = Scene { props: vec![prop(true, (0.0, 2.0))], range: None, ..Scene::default() };
    let r = run_all(clean, &flat(0.0));
    assert!(r.status().contains("all clear") && r.status_check().ok);
    let r = run_all(Scene::default(), &flat(0.0));
    assert_eq!(r.status(), "Nothing placed or drawn to check");
    assert!(!r.status_check().ok);
}

#[test]
fn the_list_is_capped_with_a_count() {
    let many =
        Scene { props: (0..MAX_FOUND + 5).map(|_| prop(true, (4.0, 6.0))).collect(), range: None, ..Scene::default() };
    let r = run_all(many, &flat(0.0));
    assert_eq!((r.findings.len(), r.more), (MAX_FOUND, 5));
    assert!(r.status().contains(&format!("{} found", MAX_FOUND + 5)));
}

#[test]
fn running_the_checks_leaves_the_mod_as_it_was() {
    let map = MapMod::default();
    let before = serde_json::to_string(&map).unwrap();
    let nets = HashMap::new();
    let scene = Scene { walls: walls_of(&map, "L4RA"), roads: roads_of(&map, &nets), ..scene() };
    let _ = run_all(scene, &flat(0.0));
    assert_eq!(serde_json::to_string(&map).unwrap(), before);
}
