//! The placement and collision checks on the real region and a template mod (needs the player's game files).

use ob_assets::world::World;
use ob_map::tools::map::format::CollisionEdit;
use ob_menus::tools::map::assets::{GameAssets, MapAssets};
use ob_studio::create::Template;
use ob_studio::placement_checks::{Run, run_all, scene_of};

extern crate self as nfsu2;
use ob_core::{fingerprint, game_fs, platform};
use ob_formats::formats;

mod testkit {
    #![allow(dead_code)]
    ob_testkit::bind!();
}

#[test]
#[cfg_attr(not(ob_game), ignore = "needs NFSU2_ROOT (the player's own game files)")]
fn the_template_mod_is_clean_and_a_wall_across_its_road_is_found() {
    let root = testkit::game_root();
    let mut world = World::load(&root, "L4RA").unwrap();
    let mut map = Template::Sprint.map("Checks");
    let race = map.races[0].clone();
    let assets = GameAssets::new(root.clone());
    let nets = std::collections::HashMap::from([(race.track, assets.road_net(race.track))]);
    world.apply_map_mods("L4RA", &[("checks".into(), map.clone())]);
    let under = |p| world.road_height_below(p);
    let before = format!("{map:?}");
    // The template alone: no wall, no gap; the run completes and nothing is a wall finding.
    let r = run_all(scene_of(&world, &map, "L4RA", &nets), &under);
    assert!(r.complete, "{}", r.status());
    assert!(r.findings.iter().all(|c| c.wall.is_none()), "{:?}", r.findings);
    // A tall wall across the road at the first checkpoint, across its direction.
    let c = race.checkpoints[0];
    let z = world.grid_ground(c.extend(1.0e5)).unwrap_or(0.0);
    map.collision.push(CollisionEdit::Wall {
        id: "block".into(),
        region: "L4RA".into(),
        from: (c.x - 15.0, c.y, z).into(),
        to: (c.x + 15.0, c.y, z).into(),
        height: 4.0,
        surface: 0,
    });
    let mut run = Run::start(scene_of(&world, &map, "L4RA", &nets));
    run.step(&under, usize::MAX);
    let r = run.report();
    assert!(r.complete);
    assert!(r.findings.iter().any(|f| f.wall.as_deref() == Some("block") && f.code.is_some()), "{:?}", r.findings);
    map.collision.pop();
    assert_eq!(format!("{map:?}"), before, "the checks never change the mod");
}
