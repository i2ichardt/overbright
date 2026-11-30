//! What the Runs workspace asks of the open editor: a race made from a run's driven line (one undo step, the race
//! opened in Races) and where a test run sends its telemetry. Runs asks through the egui context; the editor's
//! next frame does it with its state, as it does for a race against a run (`testplay::ask_ghost`).

use std::net::SocketAddr;
use std::path::PathBuf;

use ob_studio::runs::line_race::{self, Choice};

use super::state::EditorState;
use super::undo;
use crate::studio::words;

/// A race to make from a run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RaceAsk {
    /// The run file.
    pub path: PathBuf,
    /// The run's name.
    pub name: String,
}

fn ask_id() -> egui::Id {
    egui::Id::unique("editor.run_race.ask")
}

fn telemetry_id() -> egui::Id {
    egui::Id::unique("editor.run_race.telemetry")
}

/// Ask for a race from `ask` (taken by the open editor's next frame).
pub fn ask(ctx: &egui::Context, ask: RaceAsk) {
    ctx.data_mut(|d| d.insert_temp(ask_id(), ask));
    ctx.request_repaint();
}

pub(crate) fn take(ctx: &egui::Context) -> Option<RaceAsk> {
    ctx.data_mut(|d| d.remove_temp::<RaceAsk>(ask_id()))
}

/// Send the test run's telemetry to this port on this computer (None: off, as it is until asked).
pub fn set_telemetry(ctx: &egui::Context, port: Option<u16>) {
    ctx.data_mut(|d| match port {
        Some(p) => {
            d.insert_temp(telemetry_id(), SocketAddr::new(ob_map::tools::map::sim::live::LOOPBACK, p));
        }
        None => d.remove::<SocketAddr>(telemetry_id()),
    });
}

fn profile_id() -> egui::Id {
    egui::Id::unique("editor.run_race.profile")
}

/// Kept test runs write their performance trace beside the run (off until asked).
pub fn set_profile(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| {
        if on {
            d.insert_temp(profile_id(), true);
        } else {
            d.remove::<bool>(profile_id());
        }
    });
}

pub(crate) fn profile(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(profile_id())).unwrap_or(false)
}

/// Where the test run is to send its telemetry.
pub(crate) fn telemetry(ctx: &egui::Context) -> Option<SocketAddr> {
    ctx.data(|d| d.get_temp::<SocketAddr>(telemetry_id()))
}

/// Make the race of `ask`'s run line in the open mod: one undo step, selected in Races; the status says what was
/// made or why not.
pub fn make(s: &mut EditorState, ask: &RaceAsk) {
    let text = match std::fs::read_to_string(&ask.path) {
        Ok(t) => t,
        Err(e) => {
            s.status = format!("{} {}: {e}", words::t(words::CANNOT_MAKE_A_RACE), ask.name);
            return;
        }
    };
    let net = |t: u16| s.assets.road_net(t);
    let made = match line_race::make(&text, &ask.name, &s.session.map, &net, &Choice::default()) {
        Ok(m) => m,
        Err(e) => {
            s.status = format!("{} {}: {e}", words::t(words::CANNOT_MAKE_A_RACE), ask.name);
            return;
        }
    };
    let id = made.race.id.clone();
    if undo::run(s, ob_map::tools::map::sim::to_race::op(&made)).is_ok_and(|c| c.changed) {
        s.race = s.session.map.races.iter().position(|r| r.id == id);
        s.status = words::made_a_race(&made.race.name, &ask.name, made.race.checkpoints.len(), made.length);
    }
}
