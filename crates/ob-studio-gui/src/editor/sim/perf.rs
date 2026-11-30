//! The Performance tab (Runs): a test run's frame times and the game's profiler spans, read from the trace the game
//! wrote beside the run (`ob_studio::runs::perf`). The frame times are drawn as one bar for each stretch of the
//! run (the worst frame of the stretch), the long ones in the warning colours; the worst frames are listed with
//! the spans that ran in them, and Export for profiler writes the trace in the Chrome trace format a profiler
//! opens.

use egui::{Align2, Pos2, Rect, Sense, Stroke, vec2};

use super::panel::Shared;
use crate::editor::overlay::colour;
use crate::editor::state::{EditorState, Panel};
use crate::editor::theme::{self, LABEL, font};
use crate::studio::words;
use ob_studio::runs::library;
use ob_studio::runs::perf::{self, Stats, Trace, Worst};

/// How many of the longest frames are listed.
pub const WORST: usize = 8;
/// The frame-time graph's height (points).
const GRAPH_H: f32 = 110.0;
/// A frame over this many times the median is slow, over [`HITCH`] times a hitch (the warning and the error colour).
const SLOW: f64 = 1.5;
const HITCH: f64 = 3.0;

/// The tab: the run's trace read once for the run shown.
pub struct PerfTab {
    sim: Shared,
    /// The run the trace is of, and what it read as (None: the run has no trace, or it does not read).
    read: Option<(String, Result<Loaded, String>)>,
    /// The worst frame picked in the list.
    pub pick: usize,
    /// What the last export did.
    pub note: Option<String>,
}

/// A trace with the numbers worked out once.
pub struct Loaded {
    pub trace: Trace,
    pub stats: Stats,
    pub worst: Vec<Worst>,
    pub frames: Vec<perf::FrameTime>,
}

impl PerfTab {
    pub fn new(sim: Shared) -> PerfTab {
        PerfTab { sim, read: None, pick: 0, note: None }
    }

    /// The trace of run `name` in `dir`, read again when the run shown changes.
    fn load(&mut self, dir: &std::path::Path, name: &str) -> &Option<(String, Result<Loaded, String>)> {
        if self.read.as_ref().is_none_or(|r| r.0 != name) {
            self.pick = 0;
            self.note = None;
            let path = library::trace_path(dir, name);
            self.read = Some((
                name.to_string(),
                match std::fs::read_to_string(&path) {
                    Err(_) => Err(String::new()),
                    Ok(t) => perf::read(&t).map(|trace| {
                        let frames = trace.frames();
                        Loaded { stats: perf::stats(&frames), worst: trace.worst(WORST), frames, trace }
                    }),
                },
            ));
        }
        &self.read
    }
}

/// "16.7 ms (60 fps)".
pub fn ms_words(ms: f64) -> String {
    if ms > 0.0 { format!("{ms:.1} ms ({:.0} fps)", 1000.0 / ms) } else { "-".into() }
}

impl Panel for PerfTab {
    fn ui(&mut self, s: &mut EditorState, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().id_salt("runs.performance").auto_shrink([false, false]).show(ui, |ui| self.body(s, ui));
    }
}

impl PerfTab {
    fn body(&mut self, s: &mut EditorState, ui: &mut egui::Ui) {
        let name = self.sim.borrow().shown.clone();
        if name.is_empty() {
            ui.weak(words::t(words::NO_PERF));
            return;
        }
        let dir = library::dir(&s.maps, &s.session.folder);
        self.load(&dir, &name);
        let Some((_, read)) = self.read.as_ref() else { return };
        let loaded = match read {
            Ok(l) => l,
            Err(e) if e.is_empty() => {
                ui.weak(words::t(words::NO_PERF));
                return;
            }
            Err(e) => {
                ui.colored_label(colour::ERROR, format!("{name}: {e}"));
                return;
            }
        };
        let st = loaded.stats;
        let mut export = false;
        ui.horizontal_wrapped(|ui| {
            ui.strong(words::t(words::FRAME_TIMES));
            ui.monospace(format!(
                "{} · mean {} · median {} · 95 % {:.1} ms · 99 % {:.1} ms · worst {:.1} ms",
                st.frames,
                format!("{:.1} ms", st.mean_ms),
                format!("{:.1} ms", st.median_ms),
                st.p95_ms,
                st.p99_ms,
                st.worst_ms,
            ));
            if ui.button(words::t(words::EXPORT_FOR_PROFILER)).on_hover_text(words::t(words::EXPORT_FOR_PROFILER_HOVER)).clicked() {
                export = true;
            }
        });
        if export {
            self.note = Some(export_trace(&dir, &name));
        }
        let Some((_, Ok(loaded))) = self.read.as_ref() else { return };
        if let Some(n) = &self.note {
            ui.label(egui::RichText::new(n).font(font("body", 13.0)).color(theme::dim()));
        }
        if loaded.frames.is_empty() {
            ui.weak(words::t(words::PERF_NO_FRAMES));
        } else {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), GRAPH_H), Sense::hover());
            graph(ui, r, loaded, loaded.worst.get(self.pick).map(|w| w.index));
        }
        ui.columns(2, |cols| {
            cols[0].strong(words::t(words::WORST_FRAMES));
            for (i, w) in loaded.worst.iter().enumerate() {
                let line = format!("{:.2} s · {}", w.frame.at_ms / 1000.0, ms_words(w.frame.ms));
                if cols[0].selectable_label(self.pick == i, line).clicked() {
                    self.pick = i;
                }
            }
            cols[1].strong(words::t(words::PROFILER_SPANS));
            let ran: Vec<String> = match loaded.worst.get(self.pick) {
                Some(w) if !w.spans.is_empty() => w
                    .spans
                    .iter()
                    .map(|sp| format!("{} · {:.1} ms{}", sp.name, sp.ms, loaded.trace.threads.get(&sp.tid).map_or(String::new(), |t| format!(" · {t}"))))
                    .collect(),
                _ => loaded.trace.totals().iter().take(WORST).map(|t| format!("{} · {:.1} ms · {}", t.name, t.total_ms, t.count)).collect(),
            };
            for l in ran {
                cols[1].label(egui::RichText::new(l).font(font("body", 13.0)));
            }
        });
    }
}

/// Write the complete Chrome trace beside the run (`<run>-profile.json`); the words for what happened.
pub fn export_trace(dir: &std::path::Path, name: &str) -> String {
    let go = || -> Result<std::path::PathBuf, String> {
        let text = std::fs::read_to_string(library::trace_path(dir, name)).map_err(|e| e.to_string())?;
        let out = perf::export_text(&text)?;
        let to = dir.join(format!("{name}-profile.json"));
        std::fs::write(&to, out).map_err(|e| format!("{}: {e}", to.display()))?;
        Ok(to)
    };
    match go() {
        Ok(p) => format!("{} written: open it in Perfetto (ui.perfetto.dev), chrome://tracing or Speedscope", p.display()),
        Err(e) => format!("Not exported: {e}"),
    }
}

/// The frame times as bars over the run's time: each column is the longest frame in its stretch; over 1.5 times the
/// median warm, over 3 times hot; the frame picked in the list is outlined.
fn graph(ui: &mut egui::Ui, rect: Rect, l: &Loaded, pick: Option<usize>) {
    let t = theme::tokens();
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 4.0, theme::rgb(t.rail).gamma_multiply(0.5));
    p.rect_stroke(rect, 4.0, Stroke::new(1.0, theme::rgb(t.outline)), egui::StrokeKind::Inside);
    let area = Rect::from_min_max(rect.left_top() + vec2(8.0, 20.0), rect.right_bottom() - vec2(8.0, 8.0));
    let ymax = (l.stats.worst_ms.max(1.0) * 1.05) as f32;
    let (t0, t1) = (l.frames.first().map_or(0.0, |f| f.at_ms), l.frames.last().map_or(1.0, |f| f.at_ms + f.ms).max(1.0));
    p.text(rect.left_top() + vec2(8.0, 3.0), Align2::LEFT_TOP, format!("{} (ms)", words::t(words::FRAME_TIMES)), font(LABEL, 13.0), theme::dim());
    p.text(Pos2::new(area.left() + 2.0, area.top()), Align2::LEFT_TOP, format!("{ymax:.0}"), font(LABEL, 11.0), theme::dim());
    // The median line.
    let y = |ms: f64| area.bottom() - (ms as f32 / ymax) * area.height();
    let my = y(l.stats.median_ms);
    p.line_segment([Pos2::new(area.left(), my), Pos2::new(area.right(), my)], Stroke::new(1.0, theme::rgb(t.outline)));
    // One column per pixel at most: the longest frame in it.
    let cols = area.width().max(1.0) as usize;
    let mut worst: Vec<Option<(f64, usize)>> = vec![None; cols];
    for (i, f) in l.frames.iter().enumerate() {
        let c = (((f.at_ms - t0) / (t1 - t0).max(1e-6)) * cols as f64) as usize;
        let c = c.min(cols - 1);
        if worst[c].is_none_or(|w| f.ms > w.0) {
            worst[c] = Some((f.ms, i));
        }
    }
    for (c, w) in worst.iter().enumerate() {
        let Some((ms, i)) = *w else { continue };
        let col = if ms > l.stats.median_ms * HITCH {
            colour::ERROR
        } else if ms > l.stats.median_ms * SLOW {
            colour::WARN
        } else {
            colour::SELECT.gamma_multiply(0.7)
        };
        let xc = area.left() + c as f32;
        p.line_segment([Pos2::new(xc, area.bottom()), Pos2::new(xc, y(ms).max(area.top()))], Stroke::new(1.0, col));
        if Some(i) == pick {
            p.rect_stroke(Rect::from_min_max(Pos2::new(xc - 3.0, area.top()), Pos2::new(xc + 3.0, area.bottom())), 1.0, Stroke::new(1.5, colour::INK), egui::StrokeKind::Outside);
        }
    }
}
