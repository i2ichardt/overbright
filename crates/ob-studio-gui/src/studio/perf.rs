//! Studio's opt-in performance overlay (Settings ▸ Performance overlay; off until chosen, and while it is off nothing
//! of it runs): the cost of building a frame and, while the window repaints without a pause, the frame rate and the
//! frame times (mean, the slowest 1 in 100, the longest) of the last two seconds. It is the same idea as the game's
//! overlay (docs/playing/perf-overlay.md: F3 in the game) at the size Studio needs: Studio only repaints when
//! something changes, so a gap between two frames of more than a quarter second is a rest, not a slow frame, and
//! is left out of the figures.

use std::collections::VecDeque;
use std::time::Duration;

use egui::{Align2, Color32, Rect, Stroke, pos2, vec2};

use crate::editor::theme::{font, rgb, tokens};

use super::words;

/// How many frames the figures cover.
pub const WINDOW: usize = 240;
/// A gap between two frames longer than this is a rest (nothing changed), not a slow frame.
pub const REST: Duration = Duration::from_millis(250);

#[derive(Default)]
pub struct Meter {
    /// Gaps between frames that followed each other without a rest, in ms.
    gaps: VecDeque<f32>,
    /// What building a frame cost, in ms.
    cost: VecDeque<f32>,
    last: Option<std::time::Instant>,
}

fn push(q: &mut VecDeque<f32>, v: f32) {
    if q.len() == WINDOW {
        q.pop_front();
    }
    q.push_back(v);
}

/// The figures the overlay shows.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Figures {
    pub fps: f32,
    pub mean: f32,
    /// The 99th percentile of the gaps.
    pub p99: f32,
    pub max: f32,
    /// The mean cost of building a frame, and its longest.
    pub cost_mean: f32,
    pub cost_max: f32,
    pub frames: usize,
}

impl Meter {
    /// A frame began at `now` and took `cost` to build.
    pub fn frame(&mut self, now: std::time::Instant, cost: Duration) {
        if let Some(last) = self.last.replace(now) {
            let gap = now.saturating_duration_since(last);
            if gap <= REST {
                push(&mut self.gaps, gap.as_secs_f32() * 1000.0);
            } else {
                // After a rest the run of frames starts over.
                self.gaps.clear();
            }
        }
        push(&mut self.cost, cost.as_secs_f32() * 1000.0);
    }

    pub fn clear(&mut self) {
        *self = Meter::default();
    }

    pub fn figures(&self) -> Figures {
        let mean = |q: &VecDeque<f32>| if q.is_empty() { 0.0 } else { q.iter().sum::<f32>() / q.len() as f32 };
        let max = |q: &VecDeque<f32>| q.iter().copied().fold(0.0, f32::max);
        let mut sorted: Vec<f32> = self.gaps.iter().copied().collect();
        sorted.sort_by(f32::total_cmp);
        let p99 = sorted.get(((sorted.len() as f32 * 0.99).ceil() as usize).saturating_sub(1)).copied().unwrap_or(0.0);
        let m = mean(&self.gaps);
        Figures {
            fps: if m > 0.0 { 1000.0 / m } else { 0.0 },
            mean: m,
            p99,
            max: max(&self.gaps),
            cost_mean: mean(&self.cost),
            cost_max: max(&self.cost),
            frames: self.cost.len(),
        }
    }

    /// The overlay's lines: (label, value).
    pub fn lines(&self) -> Vec<(&'static str, String)> {
        let f = self.figures();
        let mut v = vec![(words::t(words::PERF_BUILD), format!("{:.2} ms   {} {:.2} ms", f.cost_mean, words::t(words::PERF_MAX), f.cost_max))];
        if f.fps > 0.0 {
            v.push((words::t(words::PERF_RATE), format!("{:.0} fps   {:.1} ms", f.fps, f.mean)));
            v.push((words::t(words::PERF_SLOW), format!("{:.1} ms   {} {:.1} ms", f.p99, words::t(words::PERF_MAX), f.max)));
        } else {
            v.push((words::t(words::PERF_RATE), words::t(words::PERF_RESTING).to_string()));
        }
        v
    }

    /// Draw the overlay at the top right under the menu bar, above everything (a layer of its own: it takes no clicks).
    pub fn draw(&self, ctx: &egui::Context, screen: Rect) {
        let t = tokens();
        let layer = egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("studio-perf-overlay"));
        let p = ctx.layer_painter(layer);
        let lines = self.lines();
        let body = font("body", 13.0);
        let (label_w, value_w) = lines.iter().fold((0.0f32, 0.0f32), |(a, b), (l, v)| {
            let w = |s: &str| p.layout_no_wrap(s.to_string(), body.clone(), Color32::WHITE).size().x;
            (a.max(w(l)), b.max(w(v)))
        });
        let size = vec2(label_w + value_w + 36.0, 14.0 + lines.len() as f32 * 18.0);
        let r = Rect::from_min_size(pos2(screen.right() - size.x - 10.0, screen.top() + 48.0), size);
        p.rect_filled(r, 6.0, Color32::from_black_alpha(215));
        p.rect(r, 6.0, Color32::TRANSPARENT, Stroke::new(1.0, rgb(t.lime)), egui::StrokeKind::Inside);
        for (i, (l, v)) in lines.iter().enumerate() {
            let y = r.top() + 9.0 + i as f32 * 18.0;
            p.text(pos2(r.left() + 12.0, y), Align2::LEFT_TOP, *l, body.clone(), rgb(t.lime));
            p.text(pos2(r.left() + 24.0 + label_w, y), Align2::LEFT_TOP, v, body.clone(), Color32::WHITE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn steady_frames_give_the_rate_and_a_rest_is_not_a_slow_frame() {
        let mut m = Meter::default();
        let t0 = Instant::now();
        for i in 0..100u32 {
            m.frame(t0 + Duration::from_millis(16 * u64::from(i)), Duration::from_micros(2000));
        }
        let f = m.figures();
        assert!((f.fps - 62.5).abs() < 0.5, "{f:?}");
        assert!((f.cost_mean - 2.0).abs() < 0.01 && f.frames == 100);
        // A rest of a second, then frames again: the figures start over and show no 1000 ms frame.
        m.frame(t0 + Duration::from_millis(16 * 99 + 1000), Duration::from_micros(2000));
        assert_eq!(m.figures().max, 0.0);
        m.frame(t0 + Duration::from_millis(16 * 99 + 1033), Duration::from_micros(2000));
        assert!((m.figures().max - 33.0).abs() < 0.5);
    }

    #[test]
    fn the_slowest_one_in_a_hundred_is_the_99th_percentile() {
        let mut m = Meter::default();
        let t0 = Instant::now();
        let mut at = 0u64;
        for i in 0..101 {
            at += if i == 50 { 40 } else { 10 };
            m.frame(t0 + Duration::from_millis(at), Duration::ZERO);
        }
        let f = m.figures();
        assert!((f.max - 40.0).abs() < 0.5 && f.p99 >= 10.0, "{f:?}");
    }

    #[test]
    fn the_window_keeps_the_last_frames_only() {
        let mut m = Meter::default();
        let t0 = Instant::now();
        for i in 0..(WINDOW as u32 * 2) {
            m.frame(t0 + Duration::from_millis(u64::from(i) * 10), Duration::ZERO);
        }
        assert_eq!(m.figures().frames, WINDOW);
    }

    #[test]
    fn an_empty_meter_says_it_is_resting() {
        let m = Meter::default();
        let l = m.lines();
        assert_eq!(l.len(), 2);
        assert_eq!(l[1].1, words::PERF_RESTING);
    }
}
