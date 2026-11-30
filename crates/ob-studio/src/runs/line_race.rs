//! A race from a recorded run's line, as the Races workspace and `runs race` make it: the choices the run and
//! the mod settle (the track, the id, the name, the track's side) made once, then
//! [`ob_map::tools::map::sim::to_race`] does the work. Plain data, so the window and the command line give the
//! same race for the same run.

use ob_formats::formats::roads::RoadNet;
use ob_map::tools::map::format::{MapMod, RaceKind};
use ob_map::tools::map::sim::ghost::GhostRun;
use ob_map::tools::map::sim::to_race::{self, Made, Options, Spacing};

/// The step the checkpoints are put at when the road is not at hand to find junctions on, m.
pub const FALLBACK_STEP: f32 = 200.0;

/// What a caller may give; everything left out is settled from the run and the mod.
#[derive(Clone, Debug, Default)]
pub struct Choice {
    pub id: Option<String>,
    pub name: Option<String>,
    pub track: Option<u16>,
    pub kind: Option<RaceKind>,
    /// Every this many metres; else at the road's junctions (every [`FALLBACK_STEP`] m with no road).
    pub every: Option<f32>,
}

/// The race of the run's line in `map`, `run_name` the run's name. `net` reads the road of a track.
pub fn make(
    run_text: &str,
    run_name: &str,
    map: &MapMod,
    net: &dyn Fn(u16) -> Option<RoadNet>,
    c: &Choice,
) -> Result<Made, String> {
    let run = GhostRun::read(run_text)?;
    let track = c.track.or((run.header.track != 0 && !run.header.race.is_empty()).then_some(run.header.track));
    let source = map.races.iter().find(|r| !run.header.race.is_empty() && r.id == run.header.race);
    let taken: Vec<String> = map.races.iter().map(|r| r.id.clone()).collect();
    let id = match &c.id {
        Some(id) if taken.contains(id) => return Err(format!("the mod already has a race `{id}`")),
        Some(id) => id.clone(),
        None => to_race::free_id(&format!("from-{run_name}"), &taken),
    };
    let net = track.and_then(net);
    let spacing = match (c.every, &net) {
        (Some(n), _) => Spacing::Every(n),
        (None, Some(_)) => Spacing::Junctions,
        (None, None) => Spacing::Every(FALLBACK_STEP),
    };
    let o = Options {
        name: c.name.clone().unwrap_or_else(|| format!("From {run_name}")),
        id,
        track,
        spacing,
        kind: c.kind,
        backward: source.is_some_and(|r| r.backward),
    };
    to_race::race_from_run(&run, net.as_ref(), &o)
}
