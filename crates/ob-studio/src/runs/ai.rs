//! What an AI car was doing over a run: its running action and goal as spans of the timeline, the speed it aimed
//! for and the point of its path it aimed at (the AI channel, docs/modding/asset-format/runs.md, `A` records).
//! Plain data like the telemetry, so the window's tracks, the markers on the 3D line and the command line's
//! `runs ai` all read the same numbers. A run written without the channel has none ([`of`] gives `None`).

use glam::Vec3;

use super::record::Recording;
use super::telemetry::Series;

/// One stretch of the timeline in which a word held (an action or a goal).
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub from: f32,
    pub to: f32,
    pub word: String,
}

/// One car's AI over a run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tracks {
    /// The running action over time (`just-drive`, `pass`, ...).
    pub actions: Vec<Span>,
    /// The goal over time (`race`, `pursuit`).
    pub goals: Vec<Span>,
    /// The speed (m/s) it aimed for.
    pub target: Series,
    /// The farthest point of the path it drove, per record that had one.
    pub aim: Vec<(f32, Vec3)>,
}

impl Tracks {
    /// The action at `time` (none before the first record).
    pub fn action_at(&self, time: f32) -> Option<&Span> {
        at(&self.actions, time)
    }

    pub fn goal_at(&self, time: f32) -> Option<&Span> {
        at(&self.goals, time)
    }

    /// The aim point at `time` (the last one at or before it).
    pub fn aim_at(&self, time: f32) -> Option<Vec3> {
        let k = self.aim.partition_point(|p| p.0 <= time);
        self.aim.get(k.checked_sub(1)?).map(|p| p.1)
    }

    /// How long each action ran, longest first (the words as in the file).
    pub fn action_time(&self) -> Vec<(String, f32)> {
        let mut v: Vec<(String, f32)> = Vec::new();
        for s in &self.actions {
            match v.iter_mut().find(|x| x.0 == s.word) {
                Some(x) => x.1 += s.to - s.from,
                None => v.push((s.word.clone(), s.to - s.from)),
            }
        }
        v.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        v
    }
}

fn at(spans: &[Span], time: f32) -> Option<&Span> {
    let k = spans.partition_point(|s| s.from <= time);
    spans.get(k.checked_sub(1)?)
}

/// Spans of the words in `words` (time, word) in time order; the last one ends at `end`.
fn spans(words: impl Iterator<Item = (f32, String)>, end: f32) -> Vec<Span> {
    let mut v: Vec<Span> = Vec::new();
    for (t, w) in words {
        match v.last_mut() {
            Some(last) if last.word == w => {}
            Some(last) => {
                last.to = t;
                v.push(Span { from: t, to: t, word: w });
            }
            None => v.push(Span { from: t, to: t, word: w }),
        }
    }
    if let Some(last) = v.last_mut() {
        last.to = end.max(last.from);
    }
    v
}

/// The AI tracks of car `id` in `rec`; `None` when the run has none for it (written without the AI channel, or a
/// car the AI does not drive: the player's own car in a recording, traffic).
pub fn of(rec: &Recording, id: u32) -> Option<Tracks> {
    let list = rec.ai.get(&id).filter(|l| !l.is_empty())?;
    let end = rec.span().map_or(list.last()?.0, |s| s.1);
    Some(Tracks {
        actions: spans(list.iter().map(|(t, a)| (*t, a.action.clone())), end),
        goals: spans(list.iter().map(|(t, a)| (*t, a.goal.clone())), end),
        target: list.iter().map(|(t, a)| (*t, a.target_speed)).collect(),
        aim: list.iter().filter_map(|(t, a)| Some((*t, a.aim?))).collect(),
    })
}

/// The cars of `rec` that have AI tracks, by id.
pub fn cars(rec: &Recording) -> Vec<u32> {
    let mut v: Vec<u32> = rec.ai.iter().filter(|(_, l)| !l.is_empty()).map(|(id, _)| *id).collect();
    v.sort_unstable();
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use ob_map::tools::map::sim::format::{AiSample, Frame, Line};

    fn run() -> Recording {
        let mut r = Recording::default();
        for tick in 0..120u64 {
            let time = tick as f32 / 60.0;
            r.push(Line::Frame(Frame { tick, time, cars: Vec::new() }));
            let (action, goal) = match tick {
                0..=59 => ("just-drive", "race"),
                60..=89 => ("pass", "race"),
                _ => ("block", "pursuit"),
            };
            if tick % 6 == 0 || tick == 60 || tick == 90 {
                let aim = (tick >= 6).then(|| Vec3::new(tick as f32, 1.0, 0.0));
                r.push(Line::Ai(AiSample { tick, car: 3, action: action.into(), goal: goal.into(), target_speed: 30.0 + tick as f32 / 10.0, aim }));
            }
        }
        r
    }

    #[test]
    fn spans_follow_the_words_and_end_with_the_run() {
        let rec = run();
        let t = of(&rec, 3).unwrap();
        assert_eq!(t.actions.iter().map(|s| (s.word.as_str(), s.from, s.to)).collect::<Vec<_>>(), [
            ("just-drive", 0.0, 1.0),
            ("pass", 1.0, 1.5),
            ("block", 1.5, 119.0 / 60.0),
        ]);
        assert_eq!(t.goals.len(), 2);
        assert_eq!(t.action_at(1.2).map(|s| s.word.as_str()), Some("pass"));
        assert_eq!(t.action_at(-1.0), None);
        assert_eq!(t.goal_at(1.9).map(|s| s.word.as_str()), Some("pursuit"));
        assert_eq!(t.target.len(), 20, "every sixth tick");
        assert_eq!(t.aim_at(0.05), None, "no aim in the first records");
        assert_eq!(t.aim_at(1.0), Some(Vec3::new(60.0, 1.0, 0.0)));
        let time = t.action_time();
        assert_eq!(time[0].0, "just-drive");
    }

    #[test]
    fn a_run_without_the_channel_has_none() {
        assert!(of(&Recording::default(), 0).is_none());
        assert!(cars(&run()) == [3]);
        assert!(of(&run(), 0).is_none());
    }
}
