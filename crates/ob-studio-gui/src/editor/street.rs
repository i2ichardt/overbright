//! Edit ▸ Select street: the props along the street the first selected prop stands on, up to the junctions at
//! both ends, as one selection (then Duplicate, Move or Delete work on the whole street at once). A street is the
//! road segment nearest the prop plus the segments that follow it while the road does not branch: at a junction
//! (an end with more than one way on) the street stops, and so does a copy made from it.
//!
//! Traced from the data: a segment's connections at each end, and the direction byte of a connection naming the
//! end of the next segment that is entered (0 the first node's end, 1 the last's; `formats::roads`, the game's
//! 0x5D53E0 search), so a street walks on out of the other end. Checked on the real Bayview roads (the test
//! `real_roads`: five streets between junctions on track 4044, a dead-end road on 4101, a loop on 4004): each
//! connection inside a street joins the end the byte names, nearer than the other end.
//! Inferred: that a junction is a place where an end, or the end entered, has more than one connection; that
//! "street" means the segments joined by single connections; and the 14 m reach of the props selected along it.

use glam::Vec2;
use std::collections::HashSet;

use super::state::EditorState;
use ob_formats::formats::roads::RoadNet;

/// How far from the road's centre line a prop still belongs to the street (metres).
pub const REACH: f32 = 14.0;
/// The most segments one street holds (a loop road ends here, not never).
const MOST_SEGMENTS: usize = 64;

/// The segments of the street through segment `start`, in no particular order: the segment itself and those the
/// road leads on to at each end while that end has exactly one way on (a junction has more).
pub fn chain(net: &RoadNet, start: usize) -> Vec<usize> {
    let mut seen: HashSet<usize> = HashSet::from([start]);
    let mut out = vec![start];
    for first_end in [false, true] {
        // Leave `at` by its end `end` (0: the first node's, 1: the last's).
        let (mut at, mut end) = (start, usize::from(first_end));
        while out.len() < MOST_SEGMENTS {
            let Some(exits) = net.segments.get(at).map(|s| &s.exits[end]) else { break };
            let [(next, dir)] = exits.as_slice() else { break };
            // The next segment's own end must be a plain join too (more ways in there is a junction).
            let joined = net.segments.get(*next).is_some_and(|n| n.exits[usize::from(*dir != 0)].len() == 1);
            if !joined || !seen.insert(*next) {
                break;
            }
            out.push(*next);
            // Entered at the start (direction 0): the road goes on from the last node.
            (at, end) = (*next, usize::from(*dir == 0));
        }
    }
    out
}

/// The squared distance from `p` to the polyline of segment `k`.
fn near(net: &RoadNet, k: usize, p: Vec2) -> f32 {
    let Some(s) = net.segments.get(k) else { return f32::INFINITY };
    let end = s.end.min(net.nodes.len());
    let mut best = f32::INFINITY;
    if end - s.first.min(end) == 1 {
        best = net.nodes[s.first].0.distance_squared(p);
    }
    for n in s.first..end.saturating_sub(1) {
        let (a, b) = (net.nodes[n].0, net.nodes[n + 1].0);
        let ab = b - a;
        let t = if ab.length_squared() > 1e-9 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
        best = best.min((a + ab * t).distance_squared(p));
    }
    best
}

/// The placements along the street of `net` that passes nearest `from`.
pub fn along(s: &EditorState, net: &RoadNet, from: Vec2) -> Vec<usize> {
    let Some(rp) = ob_map::tools::map::race::snap(net, from) else { return Vec::new() };
    let segments = chain(net, rp.segment);
    let hidden = ob_assets::world::HIDDEN_FLAG;
    (0..s.session.world.placements.len())
        .filter(|&i| s.session.world.placements[i].flags & hidden == 0)
        .filter(|&i| {
            let Some((p, _)) = ob_assets::tools::map::edit::placement_parts(&s.session.world, i) else { return false };
            segments.iter().any(|&k| near(net, k, p.truncate()) <= REACH * REACH)
        })
        .collect()
}

/// Edit ▸ Select street: the selection becomes the props along the street under the first selected prop.
pub fn select_street(s: &mut EditorState) {
    use crate::studio::words;
    let Some(&first) = s.selection.first() else {
        s.status = words::t(words::NO_STREET_HERE).into();
        return;
    };
    let Some((p, _)) = ob_assets::tools::map::edit::placement_parts(&s.session.world, first) else { return };
    let from = p.truncate();
    if let Some(t) = s.race.and_then(|k| s.session.map.races.get(k)).map(|r| r.track)
        && !s.nets.contains_key(&t)
    {
        let net = s.assets.road_net(t);
        s.nets.insert(t, net);
    }
    let found = match super::roads::race_network(s) {
        Some((_, net)) => along(s, net, from),
        None => match super::roads::overview_net(s.assets.as_ref(), &s.session.region) {
            Some((_, net)) => along(s, &net, from),
            None => Vec::new(),
        },
    };
    if found.is_empty() {
        s.status = words::t(words::NO_STREET_HERE).into();
    } else {
        s.selection = found;
        s.status = words::t(words::STREET_SELECTED).into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ob_formats::formats::roads::Segment;

    fn seg(first: usize, end: usize, exits: [Vec<(usize, u8)>; 2]) -> Segment {
        Segment {
            first,
            end,
            length: 0.0,
            spline_length: 0.0,
            exits,
            barriers: Vec::new(),
            tracks: Default::default(),
        }
    }

    /// Four segments in a row along x (0..100, 100..200, 200..300 and 300..400) where the end of the second
    /// branches into two ways on.
    pub fn street_with_a_junction() -> RoadNet {
        let mut net = RoadNet::default();
        for x in [0.0, 100.0, 100.0, 200.0, 200.0, 300.0, 300.0, 400.0] {
            net.nodes.push((Vec2::new(x, 0.0), 0));
        }
        net.segments = vec![
            seg(0, 2, [vec![], vec![(1, 0)]]),
            seg(2, 4, [vec![(0, 1)], vec![(2, 0), (3, 0)]]),
            seg(4, 6, [vec![(1, 1)], vec![]]),
            seg(6, 8, [vec![(1, 1)], vec![]]),
        ];
        net
    }

    #[test]
    fn a_street_stops_at_the_junction() {
        let net = street_with_a_junction();
        let mut c = chain(&net, 0);
        c.sort();
        assert_eq!(c, vec![0, 1], "the street ends where the road branches");
        let mut c = chain(&net, 1);
        c.sort();
        assert_eq!(c, vec![0, 1]);
        assert_eq!(chain(&net, 2), vec![2], "past the junction the branch is its own street");
    }

    #[test]
    fn select_street_stops_at_the_junction_and_a_copy_with_it() {
        use crate::editor::props::tests::state;
        use ob_assets::tools::map::edit;
        use glam::{Mat4, Vec3};
        let mut s = state();
        let put = |s: &mut EditorState, x: f32, y: f32| {
            s.session.world.add_placement("XC_CONE_01", Mat4::from_translation(Vec3::new(x, y, 0.0))).unwrap()
        };
        let past_junction = put(&mut s, 250.0, 0.0);
        let off_road = put(&mut s, 150.0, 60.0);
        s.nets.insert(1, Some(street_with_a_junction()));
        s.selection = vec![0];
        select_street(&mut s);
        let mut got = s.selection.clone();
        got.sort();
        assert!(got.contains(&0) && got.contains(&1) && got.contains(&2), "{got:?}");
        assert!(!got.contains(&past_junction) && !got.contains(&off_road), "{got:?}");
        assert_eq!(s.status, crate::studio::words::t(crate::studio::words::STREET_SELECTED));
        // Copying it copies exactly those.
        crate::editor::props::duplicate_selection(&mut s, None);
        assert_eq!(s.selection.len(), got.len(), "the copies are the street's props");
        assert!(s.selection.iter().all(|&i| edit::placement_parts(&s.session.world, i).unwrap().0.x < 200.0));
        // Nothing selected: a plain word, nothing changes.
        s.selection.clear();
        select_street(&mut s);
        assert!(s.selection.is_empty());
        assert_eq!(s.status, crate::studio::words::t(crate::studio::words::NO_STREET_HERE));
    }
}

/// The real roads (game files present; skipped without).
#[cfg(test)]
mod real_roads {
    use super::chain;
    use ob_formats::formats::roads::RoadNet;
    use ob_menus::tools::map::assets::{GameAssets, MapAssets};
    use glam::Vec2;

    /// The point at end `e` (0: first node, 1: last) of segment `k`.
    fn end_at(net: &RoadNet, k: usize, e: usize) -> Vec2 {
        let s = &net.segments[k];
        net.nodes[if e == 0 { s.first } else { s.end - 1 }].0
    }

    /// What the data itself says about a street, independent of how `chain` walks it: every connection that stays
    /// inside the street joins two points that are near each other on the map, nearer than the other end of the next segment (the direction byte names the end entered), and
    /// every connection that leaves it is at a junction (more than one way on at this end or at the entered one); a dead end has no connection.
    fn assert_street(net: &RoadNet, street: &[usize], what: &str) {
        for &k in street {
            for e in 0..2 {
                let exits = &net.segments[k].exits[e];
                for &(n, d) in exits {
                    if street.contains(&n) {
                        let (named, other) = (usize::from(d != 0), usize::from(d == 0));
                        let (gap, wrong) = (
                            end_at(net, k, e).distance(end_at(net, n, named)),
                            end_at(net, k, e).distance(end_at(net, n, other)),
                        );
                        assert!(gap < 12.0 && gap < wrong, "{what}: segment {k} end {e} meets {n} direction {d}: {gap} m, the other end {wrong} m");
                    }
                }
                for &(n, d) in exits.iter().filter(|x| !street.contains(&x.0)) {
                    let meets = net.segments[n].exits[usize::from(d != 0)].len();
                    assert!(exits.len() > 1 || meets > 1, "{what}: segment {k} end {e} leaves a plain join to {n}");
                }
            }
        }
    }

    fn sorted(mut v: Vec<usize>) -> Vec<usize> {
        v.sort();
        v
    }

    /// Select street on Bayview's real road networks (L4RA; the segment ids are the network's own, found by
    /// listing each network's chains): five streets between junctions, a dead end and a loop.
    #[test]
    #[cfg_attr(not(ob_game), ignore = "needs NFSU2_ROOT (the player's own game files)")]
    fn streets_stop_at_the_real_junctions() {
        let a = GameAssets::new(crate::testkit::game_root());
        let net = a.road_net(4044).expect("track 4044's roads");
        // (a segment on the street, the street's segments): each runs from a junction to the next one.
        let streets: [(usize, std::ops::RangeInclusive<usize>); 5] =
            [(27, 23..=31), (46, 44..=48), (37, 36..=38), (85, 84..=86), (110, 109..=111)];
        for (on, all) in streets {
            let want: Vec<usize> = all.collect();
            for &k in &want {
                assert_eq!(sorted(chain(&net, k)), want, "street through {on}, started from {k}");
            }
            assert_eq!(sorted(chain(&net, on)), want);
            assert_street(&net, &want, &format!("street {want:?}"));
            // Both ends are junctions: the next segment out is entered where more than one way meets.
            let (first, last) = (*want.first().unwrap(), *want.last().unwrap());
            let junction = |k: usize| net.segments[k].exits.iter().any(|e| e.len() > 1)
                || net.segments[k].exits.iter().flatten().any(|&(n, d)| {
                    !want.contains(&n) && net.segments[n].exits[usize::from(d != 0)].len() > 1
                });
            assert!(junction(first) && junction(last), "{want:?} does not end at junctions");
        }
        // A loop: track 4004's circuit has no junction at all and closes on itself (the walk ends on the segment it began with).
        let net = a.road_net(4004).expect("track 4004's roads");
        let ring = sorted(chain(&net, 0));
        assert!(ring.len() > 20, "{}", ring.len());
        assert!(ring.iter().all(|&k| net.segments[k].exits.iter().all(|e| e.len() == 1)));
        assert!(ring.iter().all(|&k| net.segments[k].exits.iter().flatten().all(|x| ring.contains(&x.0))), "closed");
        assert_street(&net, &ring, "the loop");
        for &k in ring.iter().step_by(5) {
            assert_eq!(sorted(chain(&net, k)), ring);
        }
        // A dead end: track 4101's road starts at segment 0, whose first end has no way on; the street runs on to
        // the other dead end.
        let net = a.road_net(4101).expect("track 4101's roads");
        assert!(net.segments[0].exits[0].is_empty());
        let road = sorted(chain(&net, 0));
        assert!(road.len() > 10 && road.contains(&0));
        let dead: Vec<usize> = road.iter().copied().filter(|&k| net.segments[k].exits.iter().any(Vec::is_empty)).collect();
        assert_eq!(dead.len(), 2, "two dead ends: {dead:?}");
        assert_street(&net, &road, "the dead-end road");
    }
}
