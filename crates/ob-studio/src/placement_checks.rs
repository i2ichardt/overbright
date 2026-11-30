//! The placement and collision checks (Studio's Validation, `checks run`): what is wrong with where the mod put its
//! props and drew its walls, found by looking at them against the region's ground and roads. View-only: nothing here
//! changes the mod.
//!
//! * **wall across a road**: a drawn wall that crosses a drivable road of the region and is tall enough to stop a car
//!   (an error when a race of the mod runs on that road, else a warning);
//! * **gap**: two drawn walls whose ends nearly meet but do not touch (a car may pass, or the barrier looks broken);
//! * **floating, sunk, buried, no ground**: an added or moved prop compared with the ground collision under it;
//! * **odd height**: a prop far above or below everything the region has, a drawn wall far taller or lower than a
//!   wall is.
//!
//! The work is a list of objects checked a few at a time ([`Run::step`]), so a window can draw between steps and
//! cancel: a run that did not reach the last object says PARTIAL ([`Report::status`]), never "all clear".

use std::collections::{HashMap, HashSet};

use glam::{Vec2, Vec3};
use ob_formats::formats::roads::RoadNet;
use ob_map::tools::map::format::{CollisionEdit, MapMod};

use crate::session::Level;
use crate::validate::{ABOVE_FLOOR_M, Check, crossing};
use crate::world_checks::Prop;

/// A prop whose lowest point is higher than this above the ground under it floats.
pub const FLOAT_M: f32 = 1.5;
/// A prop sunk into the ground by more than this (or by more than half its height) is reported.
pub const SUNK_M: f32 = 1.0;
/// A prop this far above the highest or below the lowest ground the region has is at an odd height.
pub const ODD_MARGIN_M: f32 = 100.0;
/// Wall ends further apart than this are two walls, not a gap in one barrier.
pub const GAP_MAX_M: f32 = 6.0;
/// Wall ends closer than this touch.
pub const TOUCH_M: f32 = 0.05;
/// A gap at least this wide lets a car through.
pub const CAR_GAP_M: f32 = 2.2;
/// A wall lower than this stops nothing; one taller than [`TALL_WALL_M`] is not a wall of a street.
pub const LOW_WALL_M: f32 = 0.5;
pub const TALL_WALL_M: f32 = 30.0;
/// A wall that reaches less than this above the road at a crossing does not stop a car.
const STOPS_CAR_M: f32 = 0.3;
/// Objects checked per [`Run::step`] call of a window frame.
pub const PER_FRAME: usize = 40;
/// The most findings kept; the rest are counted.
pub const MAX_FOUND: usize = 200;

/// The region's ground: the height of the highest floor at or below a point (`World::road_height_below`).
pub trait Ground {
    fn floor(&self, p: Vec3) -> Option<f32>;
}

impl<F: Fn(Vec3) -> Option<f32>> Ground for F {
    fn floor(&self, p: Vec3) -> Option<f32> {
        self(p)
    }
}

/// A drawn wall.
#[derive(Clone, Debug, PartialEq)]
pub struct Wall {
    pub id: String,
    pub from: Vec3,
    pub to: Vec3,
    pub height: f32,
}

/// A road of the region (one segment of a base track's network) and the races of the mod that run on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Road {
    pub points: Vec<Vec2>,
    pub races: Vec<usize>,
}

/// Everything a run looks at, copied from the mod and the world (the run owns it, so it can last across frames).
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub props: Vec<Prop>,
    pub walls: Vec<Wall>,
    pub roads: Vec<Road>,
    /// The lowest and highest ground height of the region.
    pub range: Option<(f32, f32)>,
    /// The mod's races' names, by index.
    pub races: Vec<String>,
}

/// The roads of `nets` (by base track), each with the races of `map` that run on it. Segments with the same ends are one.
pub fn roads_of(map: &MapMod, nets: &HashMap<u16, Option<RoadNet>>) -> Vec<Road> {
    let mut tracks: Vec<u16> = nets.keys().copied().collect();
    tracks.sort_unstable();
    let mut out: Vec<Road> = Vec::new();
    let mut seen: HashMap<[i64; 5], usize> = HashMap::new();
    for t in tracks {
        let Some(Some(net)) = nets.get(&t) else { continue };
        let races: Vec<usize> = map.races.iter().enumerate().filter(|(_, r)| r.track == t).map(|(k, _)| k).collect();
        for seg in &net.segments {
            if !seg.tracks.allows(t) {
                continue;
            }
            let points: Vec<Vec2> = (seg.first..seg.end.min(net.nodes.len())).map(|n| net.nodes[n].0).collect();
            let (Some(a), Some(b)) = (points.first(), points.last()) else { continue };
            if points.len() < 2 {
                continue;
            }
            let q = |v: f32| (v * 2.0).round() as i64;
            let key = [q(a.x), q(a.y), q(b.x), q(b.y), points.len() as i64];
            match seen.get(&key) {
                Some(&i) => {
                    for &k in &races {
                        if !out[i].races.contains(&k) {
                            out[i].races.push(k);
                        }
                    }
                }
                None => {
                    seen.insert(key, out.len());
                    out.push(Road { points, races: races.clone() });
                }
            }
        }
    }
    out
}

/// The walls `map` draws in `region`.
pub fn walls_of(map: &MapMod, region: &str) -> Vec<Wall> {
    map.collision
        .iter()
        .filter_map(|e| match e {
            CollisionEdit::Wall { id, region: r, from, to, height, .. } if r.eq_ignore_ascii_case(region) => {
                Some(Wall { id: id.clone(), from: *from, to: *to, height: *height })
            }
            _ => None,
        })
        .collect()
}

/// A finding about a prop.
fn prop_check(level: Level, code: &'static str, p: &Prop, text: String) -> Check {
    let mut c = Check::general(level, text, p.at.truncate());
    c.prop = Some(p.index);
    c.code = Some(code);
    c
}

fn wall_check(level: Level, code: &'static str, id: &str, text: String, at: Vec2) -> Check {
    let mut c = Check::general(level, text, at).wall(id);
    c.code = Some(code);
    c
}

/// The prop's findings: where it stands against the ground under it.
pub fn prop_checks(p: &Prop, ground: &dyn Ground, range: Option<(f32, f32)>) -> Vec<Check> {
    let mut out = Vec::new();
    let what = if p.added { "added" } else { "moved" };
    let (lo, hi) = p.z;
    if !p.at.is_finite() {
        out.push(prop_check(
            Level::Error,
            "prop_odd_height",
            p,
            format!("The {what} prop {} has no place (its position is not a number)", p.name),
        ));
        return out;
    }
    if let Some((g0, g1)) = range
        && (p.at.z > g1 + ODD_MARGIN_M || p.at.z < g0 - ODD_MARGIN_M)
    {
        out.push(prop_check(
            Level::Warning,
            "prop_odd_height",
            p,
            format!(
                "The {what} prop {} is at height {:.0} m, far from the region's ground ({:.0} to {:.0} m)",
                p.name, p.at.z, g0, g1
            ),
        ));
        return out;
    }
    // The ground under the prop's top: the highest floor at or below it.
    match ground.floor(Vec3::new(p.at.x, p.at.y, hi + 0.1)) {
        None => {
            let any = ground.floor(Vec3::new(p.at.x, p.at.y, 1.0e6));
            let text = match any {
                Some(z) => format!(
                    "The {what} prop {} is under the ground: the ground is {:.0} m above its top, so it is never seen",
                    p.name,
                    z - hi
                ),
                None => format!("The {what} prop {} has no ground under it (outside the region's collision)", p.name),
            };
            let (level, code) =
                if any.is_some() { (Level::Warning, "prop_buried") } else { (Level::Info, "prop_no_ground") };
            out.push(prop_check(level, code, p, text));
        }
        Some(floor) => {
            let height = (hi - lo).max(0.0);
            if lo - floor > FLOAT_M {
                out.push(prop_check(
                    Level::Warning,
                    "prop_floating",
                    p,
                    format!("The {what} prop {} floats {:.1} m above the ground", p.name, lo - floor),
                ));
            } else if floor >= hi {
                out.push(prop_check(
                    Level::Warning,
                    "prop_buried",
                    p,
                    format!("The {what} prop {} is buried: the ground is {:.1} m above its top", p.name, floor - hi),
                ));
            } else if floor - lo > SUNK_M.min(height * 0.5).max(0.1) {
                out.push(prop_check(
                    Level::Warning,
                    "prop_sunk",
                    p,
                    format!(
                        "The {what} prop {} is sunk {:.1} m into the ground (it is {:.1} m tall)",
                        p.name,
                        floor - lo,
                        height
                    ),
                ));
            }
        }
    }
    out
}

/// The wall's findings by itself: a height no wall has.
pub fn wall_height_checks(w: &Wall) -> Vec<Check> {
    let at = ((w.from + w.to) * 0.5).truncate();
    if !(w.height.is_finite() && w.height >= LOW_WALL_M) {
        return vec![wall_check(
            Level::Warning,
            "wall_odd_height",
            &w.id,
            format!("The drawn wall {} is {:.2} m tall: a wall under {LOW_WALL_M} m stops nothing", w.id, w.height),
            at,
        )];
    }
    if w.height > TALL_WALL_M {
        return vec![wall_check(
            Level::Warning,
            "wall_odd_height",
            &w.id,
            format!("The drawn wall {} is {:.0} m tall, taller than any street wall", w.id, w.height),
            at,
        )];
    }
    Vec::new()
}

/// A drawn wall that crosses a road (at most one finding per wall, at the first crossing).
pub fn across_road(w: &Wall, roads: &[Road], ground: &dyn Ground, races: &[String]) -> Option<Check> {
    let (a, b) = (w.from.truncate(), w.to.truncate());
    let (lo, hi) = (a.min(b) - Vec2::splat(1.0), a.max(b) + Vec2::splat(1.0));
    let base = w.from.z.min(w.to.z);
    let mut first: Option<Vec2> = None;
    let mut on: Vec<usize> = Vec::new();
    let mut count = 0;
    for r in roads {
        let (rl, rh) =
            r.points.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(l, h), p| (l.min(*p), h.max(*p)));
        if rh.x < lo.x || rl.x > hi.x || rh.y < lo.y || rl.y > hi.y {
            continue;
        }
        let Some(x) = crossing(&r.points, a, b) else { continue };
        // Does it stand in a car's way there?
        let floor = ground.floor(x.extend(base + w.height + 0.1)).or_else(|| ground.floor(x.extend(1.0e6)));
        let stops = match floor {
            Some(f) => base <= f + ABOVE_FLOOR_M && base + w.height > f + STOPS_CAR_M,
            None => true,
        };
        if !stops {
            continue;
        }
        count += 1;
        first.get_or_insert(x);
        for &k in &r.races {
            if !on.contains(&k) {
                on.push(k);
            }
        }
    }
    let at = first?;
    on.sort_unstable();
    let (level, tail) = if on.is_empty() {
        (Level::Warning, String::new())
    } else {
        let names: Vec<&str> = on.iter().map(|&k| races.get(k).map_or("?", |s| s.as_str())).collect();
        (Level::Error, format!("; the race{} {} runs on it", if on.len() == 1 { "" } else { "s" }, names.join(", ")))
    };
    Some(wall_check(
        level,
        "wall_across_road",
        &w.id,
        format!(
            "The drawn wall {} stands across {} road{} where cars drive{tail}",
            w.id,
            count,
            if count == 1 { "" } else { "s" }
        ),
        at,
    ))
}

/// Whether `p` is on the segment `a` → `b` (within [`TOUCH_M`]), in the plane.
fn on_segment(p: Vec2, a: Vec2, b: Vec2) -> bool {
    let d = b - a;
    let t = if d.length_squared() < 1e-9 { 0.0 } else { ((p - a).dot(d) / d.length_squared()).clamp(0.0, 1.0) };
    p.distance(a + d * t) <= TOUCH_M
}

/// The gaps between the free ends of wall `i` and the ends of walls after it.
pub fn gaps(i: usize, walls: &[Wall]) -> Vec<Check> {
    let w = &walls[i];
    let free = |p: Vec3, but: usize| {
        !walls.iter().enumerate().any(|(j, o)| j != but && on_segment(p.truncate(), o.from.truncate(), o.to.truncate()))
    };
    let mut out = Vec::new();
    for (j, o) in walls.iter().enumerate().skip(i + 1) {
        let mut best: Option<(f32, Vec3, Vec3)> = None;
        for e in [w.from, w.to] {
            for f in [o.from, o.to] {
                let d = e.truncate().distance(f.truncate());
                if d > TOUCH_M && d <= GAP_MAX_M && (e.z - f.z).abs() <= ABOVE_FLOOR_M && best.is_none_or(|b| d < b.0) {
                    best = Some((d, e, f));
                }
            }
        }
        let Some((d, e, f)) = best else { continue };
        if !free(e, i) || !free(f, j) {
            continue;
        }
        let tail = if d >= CAR_GAP_M {
            "a car can drive through"
        } else {
            "too narrow for a car, but the barrier looks broken"
        };
        out.push(wall_check(
            Level::Warning,
            "wall_gap",
            &w.id,
            format!("The drawn walls {} and {} leave a gap of {d:.1} m between their ends; {tail}", w.id, o.id),
            ((e + f) * 0.5).truncate(),
        ));
    }
    out
}

/// A run of the checks over a [`Scene`]: objects are taken a few at a time, so a window stays alive and can cancel.
#[derive(Debug)]
pub struct Run {
    scene: Scene,
    next: usize,
    found: Vec<Check>,
    more: usize,
    cancelled: bool,
}

/// What a run knows so far.
#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub findings: Vec<Check>,
    /// Every object was checked.
    pub complete: bool,
    pub done: usize,
    pub total: usize,
    /// Findings left out after [`MAX_FOUND`].
    pub more: usize,
}

impl Report {
    /// The line the Validation tab and `checks run` show for the run: a run that did not finish says PARTIAL and
    /// never claims the rest is fine.
    pub fn status(&self) -> String {
        let n = self.findings.len() + self.more;
        if !self.complete {
            let found = if n == 0 { "no problem found so far".to_string() } else { format!("{n} found so far") };
            return format!(
                "PARTIAL: {} of {} placed or drawn objects checked, {found}; the rest was not checked",
                self.done, self.total
            );
        }
        match (self.total, n) {
            (0, _) => "Nothing placed or drawn to check".into(),
            (t, 0) => format!("Placement and collision: all clear ({t} objects checked)"),
            (t, n) => format!("Placement and collision: {n} found ({t} objects checked)"),
        }
    }

    /// The status as an entry of its own (a tick when complete and clear, information otherwise, a warning when partial).
    pub fn status_check(&self) -> Check {
        let ok = self.complete && self.findings.is_empty() && self.more == 0 && self.total > 0;
        let level = if self.complete { Level::Info } else { Level::Warning };
        let mut c = Check::general(level, self.status(), Vec2::ZERO);
        c.at = None;
        c.ok = ok;
        c.code = Some(if self.complete { "placement_done" } else { "placement_partial" });
        c
    }
}

impl Run {
    pub fn start(scene: Scene) -> Run {
        Run { scene, next: 0, found: Vec::new(), more: 0, cancelled: false }
    }

    fn total(&self) -> usize {
        self.scene.props.len() + self.scene.walls.len()
    }

    /// Nothing is left to check, or the run was cancelled.
    pub fn finished(&self) -> bool {
        self.cancelled || self.next >= self.total()
    }

    pub fn cancel(&mut self) {
        self.cancelled = true;
    }

    fn keep(&mut self, mut found: Vec<Check>) {
        for c in found.drain(..) {
            if self.found.len() < MAX_FOUND {
                self.found.push(c);
            } else {
                self.more += 1;
            }
        }
    }

    /// Check up to `budget` more objects. True while there are more to check.
    pub fn step(&mut self, ground: &dyn Ground, budget: usize) -> bool {
        let mut left = budget;
        while left > 0 && !self.finished() {
            let i = self.next;
            let found = if i < self.scene.props.len() {
                prop_checks(&self.scene.props[i], ground, self.scene.range)
            } else {
                let w = i - self.scene.props.len();
                let wall = &self.scene.walls[w];
                let mut f = wall_height_checks(wall);
                f.extend(across_road(wall, &self.scene.roads, ground, &self.scene.races));
                f.extend(gaps(w, &self.scene.walls));
                f
            };
            self.keep(found);
            self.next += 1;
            left -= 1;
        }
        !self.finished()
    }

    pub fn report(&self) -> Report {
        Report {
            findings: self.found.clone(),
            complete: !self.cancelled && self.next >= self.total(),
            done: self.next.min(self.total()),
            total: self.total(),
            more: self.more,
        }
    }
}

/// Run every check to the end (the command line's way).
pub fn run_all(scene: Scene, ground: &dyn Ground) -> Report {
    let mut run = Run::start(scene);
    run.step(ground, usize::MAX);
    run.report()
}

/// The scene of the edited world: its added and moved props, the mod's drawn walls and the roads.
pub fn scene_of(
    world: &ob_assets::world::World,
    map: &MapMod,
    region: &str,
    nets: &HashMap<u16, Option<RoadNet>>,
) -> Scene {
    let (lo, hi) = world.bounds();
    Scene {
        props: crate::world_checks::props_of(world),
        walls: walls_of(map, region),
        roads: roads_of(map, nets),
        range: world.has_floors().then_some((lo.z, hi.z)).filter(|(a, b)| a.is_finite() && b.is_finite()),
        races: map.races.iter().map(|r| if r.name.is_empty() { r.id.clone() } else { r.name.clone() }).collect(),
    }
}

/// The ids of the walls in `findings` (for tests and scripts).
pub fn wall_ids(findings: &[Check]) -> HashSet<&str> {
    findings.iter().filter_map(|c| c.wall.as_deref()).collect()
}

#[cfg(test)]
#[path = "placement_checks_tests.rs"]
mod tests;
