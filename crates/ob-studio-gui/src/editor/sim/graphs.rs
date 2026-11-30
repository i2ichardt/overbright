//! The Telemetry tab: a chosen car's speed and its distance from the racing line (and, in a run written with the
//! drive channels, its gear, throttle, brake and steering input) over the run's time, the run
//! shown in lime and the run compared (the ghost) in the info colour, a tick for each event of the car, and a
//! line at the time shown; a click or drag on a graph scrubs the playback (the timeline's own). The values are
//! `telemetry`'s, which reads them from the run file.

use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, vec2};

use super::panel::{Shared, Sim, clock, ghost_colour, label_name};
use super::ai::{self, Span, Tracks};
use super::telemetry::{self, Line, Series, Telemetry};
use crate::editor::overlay::colour;
use crate::editor::state::{EditorState, Panel};
use crate::editor::theme::{self, LABEL, font};
use crate::studio::words;

/// A graph's least height (points); below it the tab scrolls.
pub const GRAPH_MIN_H: f32 = 64.0;
/// Under this width the two graphs sit one over the other.
const SIDE_BY_SIDE_FROM: f32 = 560.0;
/// The gap between two graphs (points).
const GAP: f32 = 8.0;
/// An AI track's height (points).
const STRIP_H: f32 = 22.0;
/// The row of the car's name and the readouts over the graphs (points).
const HEADER_H: f32 = 36.0;
/// m/s to km/h.
const KMH: f32 = 3.6;

/// The channels the tab shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Speed,
    Lateral,
    Gear,
    Throttle,
    Brake,
    Steering,
}

impl Channel {
    /// The channels a car's telemetry has, in the order the tab draws them (the drive ones only in a run that
    /// carries them).
    pub fn of(t: &Telemetry) -> Vec<Channel> {
        let mut v = vec![Channel::Speed, Channel::Lateral];
        v.extend([Channel::Gear, Channel::Throttle, Channel::Brake, Channel::Steering].into_iter().filter(|c| series(t, *c).is_some()));
        v
    }

    pub fn name(self) -> &'static str {
        match self {
            Channel::Speed => "Speed",
            Channel::Lateral => "Off the racing line",
            Channel::Gear => "Gear",
            Channel::Throttle => "Throttle",
            Channel::Brake => "Brake",
            Channel::Steering => "Steering input",
        }
    }
    fn unit(self) -> &'static str {
        match self {
            Channel::Speed => "km/h",
            Channel::Lateral => "m",
            Channel::Gear => "R, N, 1..",
            Channel::Throttle | Channel::Brake => "%",
            Channel::Steering => "% right",
        }
    }
    /// The factor from the run file's unit to the one shown.
    fn scale(self) -> f32 {
        match self {
            Channel::Speed => KMH,
            Channel::Lateral | Channel::Gear => 1.0,
            Channel::Throttle | Channel::Brake | Channel::Steering => 100.0,
        }
    }
}

/// The channel of `t` (the lateral one may be missing).
pub fn series(t: &Telemetry, c: Channel) -> Option<&Series> {
    match c {
        Channel::Speed => Some(&t.speed),
        Channel::Lateral => t.lateral.as_ref(),
        Channel::Gear => t.gear.as_ref(),
        Channel::Throttle => t.throttle.as_ref(),
        Channel::Brake => t.brake.as_ref(),
        Channel::Steering => t.steer.as_ref(),
    }
}

/// The racing line of the run's race in this mod, when it is there.
pub fn line_of(s: &EditorState, sim: &Sim) -> Option<Line> {
    let id = sim.rec.header.as_ref().map(|h| h.race.as_str()).filter(|r| !r.is_empty())?;
    Line::of(s.session.map.races.iter().find(|r| r.id == id)?)
}

/// The car the tab shows: the one chosen, else the one followed, else the first racer.
pub fn car(sim: &Sim) -> Option<u32> {
    let racers = sim.rec.racers();
    sim.tele_car
        .filter(|c| racers.contains(c))
        .or(sim.play.follow.filter(|c| racers.contains(c)))
        .or(racers.first().copied())
}

/// The colour an action is drawn in (the strips and the marks over the 3D view).
pub fn action_colour(word: &str) -> Color32 {
    match word {
        "just-drive" => colour::DIM,
        "pass" => colour::SELECT,
        "pursuit" => colour::INK,
        "block" | "avoid" | "drag-lane" => colour::WARN,
        "got-hit" | "recover" | "drag-wall" | "drag-hit" => colour::ERROR,
        _ => ghost_colour(),
    }
}

/// An action as the window says it (a word the table does not have: as the file has it).
pub fn action_name(word: &str) -> String {
    let known = match word {
        "just-drive" => words::AI_JUST_DRIVE,
        "pass" => words::AI_PASS,
        "block" => words::AI_BLOCK,
        "got-hit" => words::AI_GOT_HIT,
        "avoid" => words::AI_AVOID,
        "recover" => words::AI_RECOVER,
        "pursuit" => words::AI_PURSUIT,
        "drag-lane" => words::AI_DRAG_LANE,
        "drag-wall" => words::AI_DRAG_WALL,
        "drag-hit" => words::AI_DRAG_HIT,
        _ => return word.to_string(),
    };
    words::t(known).to_string()
}

/// A goal as the window says it.
pub fn goal_name(word: &str) -> String {
    match word {
        "race" => words::t(words::RACE).to_string(),
        "pursuit" => words::t(words::AI_GOAL_PURSUIT).to_string(),
        w => w.to_string(),
    }
}

/// The bottom tab.
pub struct TelemetryTab(pub Shared);

/// What the tab drew (the layout checks).
#[derive(Clone, Debug, Default)]
pub struct Drawn {
    pub graphs: Vec<Rect>,
}

impl Panel for TelemetryTab {
    fn ui(&mut self, s: &mut EditorState, ui: &mut egui::Ui) {
        let mut sim = self.0.borrow_mut();
        let sim = &mut *sim;
        let Some((lo, hi)) = sim.rec.span() else {
            ui.weak("No run shown. Open one in the list on the left, or Simulate a race.");
            return;
        };
        let Some(id) = car(sim) else {
            ui.weak("This run has no racers to show.");
            return;
        };
        let line = line_of(s, sim);
        let a = telemetry::of(&sim.rec, id, line.as_ref());
        let b = sim.ghost.as_ref().map(|g| telemetry::of(g, id, line.as_ref()));
        let tracks = ai::of(&sim.rec, id);
        let avail = ui.available_height();
        let mut graphs_drawn: Vec<Rect> = Vec::new();
        egui::ScrollArea::vertical().id_salt("runs.telemetry").auto_shrink([false, false]).show(ui, |ui| {
        let racers = sim.rec.racers();
        ui.horizontal_wrapped(|ui| {
            let mut pick = None;
            egui::ComboBox::from_id_salt("runs.car")
                .width(150.0)
                .selected_text(super::panel::short(&label_name(&sim.rec, id)))
                .show_ui(ui, |ui| {
                    for r in &racers {
                        if ui.selectable_label(*r == id, label_name(&sim.rec, *r)).clicked() {
                            pick = Some(*r);
                        }
                    }
                })
                .response
                .on_hover_text("The car whose telemetry is shown");
            if let Some(r) = pick {
                sim.tele_car = Some(r);
            }
            key(ui, colour::SELECT, if sim.shown.is_empty() { "this run" } else { &sim.shown });
            if sim.ghost.is_some() {
                key(ui, ghost_colour(), &format!("B: {}", sim.ghost_name));
            }
            let time = sim.play.time;
            let (va, vb) = (value_at(&a.speed, time), b.as_ref().and_then(|b| value_at(&b.speed, time)));
            ui.monospace(readout("Speed", va.map(|v| v * KMH), vb.map(|v| v * KMH), "km/h"));
            if let Some(l) = a.lateral.as_ref() {
                let vb = b.as_ref().and_then(|b| b.lateral.as_ref()).and_then(|l| value_at(l, time));
                ui.monospace(readout("Off line", value_at(l, time), vb, "m"));
            }
            if let Some(g) = a.gear.as_ref() {
                ui.monospace(format!("Gear {}", gear_name(value_at(g, time))));
            }
        });
        let w = ui.available_width();
        let ai_h = if tracks.is_some() { 2.0 * (STRIP_H + 4.0) } else if sim.rec.ai.is_empty() { 20.0 } else { 0.0 };
        let h = (avail - HEADER_H - ai_h).max(GRAPH_MIN_H);
        let side = w >= SIDE_BY_SIDE_FROM;
        let channels = Channel::of(&a);
        let cols = if side { 2 } else { 1 };
        let rows = channels.len().div_ceil(cols);
        let (gw, gh) = ((w - GAP * (cols - 1) as f32) / cols as f32, (h / rows as f32).max(GRAPH_MIN_H));
        let mut drawn = Drawn::default();
        let mut scrub = None;
        for row in channels.chunks(cols) {
            ui.horizontal(|ui| {
                for &c in row {
                    let (r, resp) = ui.allocate_exact_size(vec2(gw, gh), Sense::click_and_drag());
                    drawn.graphs.push(r);
                    plot(ui, r, &resp, c, &a, b.as_ref(), tracks.as_ref(), sim, (lo, hi), &mut scrub);
                }
            });
        }
        match &tracks {
            Some(t) => {
                ai_strips(ui, w, t, sim, (lo, hi), &mut scrub);
            }
            None if sim.rec.ai.is_empty() => {
                ui.label(egui::RichText::new(words::t(words::AI_NONE)).font(font("body", 13.0)).color(theme::dim()));
            }
            None => {}
        }
        if let Some(t) = scrub {
            sim.play.seek_frame(&sim.rec, t);
        }
            graphs_drawn = drawn.graphs;
        });
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("runs.graphs"), graphs_drawn));
    }
}

/// The AI tracks under the plots: the action and the goal over the run's time, each stretch in its own colour with
/// its word in it when it is wide enough; a click or drag scrubs the playback, the hover says the word and when.
fn ai_strips(ui: &mut egui::Ui, w: f32, t: &Tracks, sim: &Sim, (lo, hi): (f32, f32), scrub: &mut Option<f32>) {
    for (title, spans, goal) in [(words::AI_ACTION, &t.actions, false), (words::AI_GOAL, &t.goals, true)] {
        let (r, resp) = ui.allocate_exact_size(vec2(w, STRIP_H), Sense::click_and_drag());
        let p = ui.painter_at(r);
        let tk = theme::tokens();
        p.rect_filled(r, 4.0, theme::rgb(tk.rail).gamma_multiply(0.5));
        let to = |time: f32| r.left() + (time - lo) / (hi - lo).max(1e-6) * r.width();
        for s in spans {
            let band = Rect::from_min_max(Pos2::new(to(s.from.max(lo)), r.top() + 1.0), Pos2::new(to(s.to.min(hi)).max(to(s.from.max(lo)) + 1.0), r.bottom() - 1.0));
            let name = if goal { goal_name(&s.word) } else { action_name(&s.word) };
            let col = if goal { goal_colour(&s.word) } else { action_colour(&s.word) };
            p.rect_filled(band, 2.0, col.gamma_multiply(0.45));
            if band.width() > 8.0 * name.chars().count() as f32 * 0.9 {
                p.with_clip_rect(band).text(band.left_center() + vec2(4.0, 0.0), Align2::LEFT_CENTER, name, font("body", 12.0), colour::INK);
            }
        }
        let tag = p.layout_no_wrap(words::t(title).to_string(), font(LABEL, 11.0), theme::dim());
        let at = Pos2::new(r.right() - tag.size().x - 6.0, r.center().y - tag.size().y / 2.0);
        p.rect_filled(Rect::from_min_size(at, tag.size()).expand2(vec2(3.0, 0.0)), 2.0, colour::SHADOW);
        p.galley(at, tag, theme::dim());
        let x = to(sim.play.time.clamp(lo, hi));
        p.line_segment([Pos2::new(x, r.top()), Pos2::new(x, r.bottom())], Stroke::new(1.5, colour::SELECT));
        if let Some(at) = resp.hover_pos().filter(|_| !resp.dragged()) {
            let time = lo + ((at.x - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0) * (hi - lo);
            let word = if goal { t.goal_at(time) } else { t.action_at(time) };
            let said = word.map_or(String::new(), |s: &Span| if goal { goal_name(&s.word) } else { action_name(&s.word) });
            resp.clone().on_hover_text(format!("{}: {said} · {}", words::t(title), clock(time)));
        }
        if (resp.clicked() || resp.dragged())
            && let Some(at) = resp.interact_pointer_pos()
        {
            *scrub = Some(lo + ((at.x - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0) * (hi - lo));
        }
        ui.add_space(4.0);
    }
}

fn goal_colour(word: &str) -> Color32 {
    if word == "race" { colour::DIM } else { colour::WARN }
}

fn key(ui: &mut egui::Ui, c: Color32, text: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
    ui.painter().rect_filled(r, 2.0, c);
    ui.label(text);
    ui.add_space(6.0);
}

/// The rects of the graphs last drawn (the layout check).
pub fn drawn(ctx: &egui::Context) -> Vec<Rect> {
    ctx.data(|d| d.get_temp::<Vec<Rect>>(egui::Id::new("runs.graphs"))).unwrap_or_default()
}

fn value_at(s: &[(f32, f32)], t: f32) -> Option<f32> {
    telemetry::value_at(s, t)
}

/// The gear a graph's value means: R, N or the number.
pub fn gear_name(v: Option<f32>) -> String {
    match v.map(|v| v.round() as i32) {
        None => "-".into(),
        Some(-1) => "R".into(),
        Some(0) => "N".into(),
        Some(g) => g.to_string(),
    }
}

/// "Speed 123 km/h (B 120)".
pub fn readout(name: &str, a: Option<f32>, b: Option<f32>, unit: &str) -> String {
    let n = |v: Option<f32>| v.map_or("-".to_string(), |v| format!("{v:.0}"));
    match b {
        Some(_) => format!("{name} {} / B {} {unit}", n(a), n(b)),
        None => format!("{name} {} {unit}", n(a)),
    }
}

/// One graph in `rect`.
#[allow(clippy::too_many_arguments)]
fn plot(
    ui: &mut egui::Ui,
    rect: Rect,
    resp: &egui::Response,
    c: Channel,
    a: &Telemetry,
    b: Option<&Telemetry>,
    ai: Option<&Tracks>,
    sim: &Sim,
    (lo, hi): (f32, f32),
    scrub: &mut Option<f32>,
) {
    let t = theme::tokens();
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 4.0, theme::rgb(t.rail).gamma_multiply(0.5));
    p.rect_stroke(rect, 4.0, Stroke::new(1.0, theme::rgb(t.outline)), egui::StrokeKind::Inside);
    p.text(
        rect.left_top() + vec2(8.0, 4.0),
        Align2::LEFT_TOP,
        format!("{} ({})", c.name(), c.unit()),
        font(LABEL, 13.0),
        theme::dim(),
    );
    let Some(sa) = series(a, c) else {
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "No racing line: this run's race is not in the open mod",
            font("body", 14.0),
            theme::dim(),
        );
        return;
    };
    let sb = b.and_then(|b| series(b, c));
    let k = c.scale();
    // The speed the AI aimed for, over the speed driven.
    let target = ai.filter(|_| c == Channel::Speed).map(|t| &t.target).filter(|t| !t.is_empty());
    let (mut ymin, mut ymax) = (f32::INFINITY, f32::NEG_INFINITY);
    for s in [Some(sa), sb, target].into_iter().flatten() {
        if let Some((l, h)) = telemetry::range(s) {
            ymin = ymin.min(l * k);
            ymax = ymax.max(h * k);
        }
    }
    if !ymin.is_finite() {
        return;
    }
    match c {
        Channel::Speed => ymin = 0.0,
        Channel::Throttle | Channel::Brake => (ymin, ymax) = (0.0, 100.0),
        Channel::Steering => (ymin, ymax) = (-100.0, 100.0),
        Channel::Gear => (ymin, ymax) = (-1.0, ymax.max(1.0).ceil()),
        Channel::Lateral => {
            let m = ymin.abs().max(ymax.abs()).max(2.0);
            (ymin, ymax) = (-m, m);
        }
    }
    if ymax - ymin < 1e-3 {
        ymax = ymin + 1.0;
    }
    let area = Rect::from_min_max(rect.left_top() + vec2(8.0, 24.0), rect.right_bottom() - vec2(8.0, 12.0));
    let to = |time: f32, v: f32| {
        Pos2::new(
            area.left() + (time - lo) / (hi - lo).max(1e-6) * area.width(),
            area.bottom() - (v - ymin) / (ymax - ymin) * area.height(),
        )
    };
    let grid = Stroke::new(1.0, theme::rgb(t.outline).gamma_multiply(0.5));
    if matches!(c, Channel::Lateral | Channel::Steering) {
        p.line_segment([to(lo, 0.0), to(hi, 0.0)], grid);
    }
    for (v, side) in [(ymin, Align2::LEFT_BOTTOM), (ymax, Align2::LEFT_TOP)] {
        p.text(Pos2::new(area.left() + 2.0, to(lo, v).y), side, format!("{v:.0}"), font(LABEL, 11.0), theme::dim());
    }
    // The green light.
    if lo < 0.0 && hi > 0.0 {
        let x = to(0.0, 0.0).x;
        p.line_segment([Pos2::new(x, area.top()), Pos2::new(x, area.bottom())], grid);
    }
    let draw = |s: &Series, col: Color32, w: f32| {
        // At most a point a pixel: the graph is a view, the file keeps every frame.
        let step = (s.len() as f32 / area.width().max(1.0)).ceil().max(1.0) as usize;
        let pts: Vec<Pos2> = s.iter().step_by(step).map(|&(time, v)| to(time, v * k)).collect();
        p.add(egui::Shape::line(pts, Stroke::new(w, col)));
    };
    if let Some(s) = sb {
        draw(s, ghost_colour(), 1.5);
    }
    if let Some(s) = target {
        draw(s, colour::WARN, 1.2);
        p.text(
            Pos2::new(area.right() - 4.0, rect.top() + 4.0),
            Align2::RIGHT_TOP,
            words::t(words::AI_TARGET_SPEED),
            font(LABEL, 12.0),
            colour::WARN,
        );
    }
    draw(sa, colour::SELECT, 1.8);
    // The car's events: a tick on the bottom edge, the checkpoints dim.
    for &(time, kind, _) in &a.events {
        let col = match kind {
            super::format::EventKind::Checkpoint | super::format::EventKind::Lap => colour::DIM,
            super::format::EventKind::Crash | super::format::EventKind::Stuck => colour::ERROR,
            _ => colour::WARN,
        };
        let x = to(time, 0.0).x;
        p.line_segment([Pos2::new(x, area.bottom() - 6.0), Pos2::new(x, area.bottom())], Stroke::new(2.0, col));
    }
    if let Some(t) = sim.parts_at {
        let x = to(t, 0.0).x;
        p.line_segment(
            [Pos2::new(x, area.top()), Pos2::new(x, area.bottom())],
            Stroke::new(1.0, ghost_colour().gamma_multiply(0.7)),
        );
    }
    let x = to(sim.play.time.clamp(lo, hi), 0.0).x;
    p.line_segment([Pos2::new(x, area.top()), Pos2::new(x, area.bottom())], Stroke::new(1.5, colour::SELECT));
    if let Some(at) = resp.hover_pos().filter(|_| !resp.dragged()) {
        let time = lo + ((at.x - area.left()) / area.width().max(1.0)).clamp(0.0, 1.0) * (hi - lo);
        let tip = match value_at(sa, time) {
            Some(v) if c == Channel::Gear => format!("Gear {} at {}", gear_name(Some(v)), clock(time)),
            Some(v) => format!("{}: {:.1} {} at {}", c.name(), v * k, c.unit(), clock(time)),
            None => clock(time),
        };
        resp.clone().on_hover_text(format!("{tip} (click: show it)"));
    }
    if (resp.clicked() || resp.dragged())
        && let Some(at) = resp.interact_pointer_pos()
    {
        *scrub = Some(lo + ((at.x - area.left()) / area.width().max(1.0)).clamp(0.0, 1.0) * (hi - lo));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readouts_say_both_runs() {
        assert_eq!(readout("Speed", Some(72.0), None, "km/h"), "Speed 72 km/h");
        assert_eq!(readout("Speed", Some(72.0), Some(70.4), "km/h"), "Speed 72 / B 70 km/h");
        assert_eq!(readout("Off line", None, None, "m"), "Off line - m");
        assert_eq!((gear_name(Some(-1.0)), gear_name(Some(0.0)), gear_name(Some(3.0)), gear_name(None)), ("R".into(), "N".into(), "3".into(), "-".into()));
    }

    #[test]
    fn drive_graphs_only_for_a_run_that_has_the_channels() {
        let mut t = Telemetry::default();
        assert_eq!(Channel::of(&t), [Channel::Speed, Channel::Lateral]);
        (t.gear, t.throttle, t.brake, t.steer) = (Some(vec![]), Some(vec![]), Some(vec![]), Some(vec![]));
        assert_eq!(Channel::of(&t).len(), 6);
    }
}
