//! A test run's performance: the Chrome trace the game writes while it runs (`NFSU2_TRACE`, ob-core's `prof`) read
//! back as frame times and spans. The game puts one `frame` span in it for each frame drawn and one span for each
//! `prof::span` scope (the loads and the like), with the thread each ran on. Plain data, so the Runs window's
//! Performance tab and the command line's `runs perf` read the same numbers; the trace itself is what a profiler
//! opens (Perfetto, chrome://tracing, Speedscope), so exporting it is writing the file out in the format's
//! complete form ([`export_text`]).

use std::collections::BTreeMap;

use serde_json::Value;

/// The name of the span the game writes once per frame drawn.
pub const FRAME: &str = "frame";

/// One span of the trace.
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub name: String,
    pub tid: u64,
    /// Start since the trace began, ms.
    pub at_ms: f64,
    pub ms: f64,
    /// The thread's CPU time over the span, ms, when the game measured it.
    pub cpu_ms: Option<f64>,
}

impl Span {
    pub fn end_ms(&self) -> f64 {
        self.at_ms + self.ms
    }
}

/// One frame drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameTime {
    pub at_ms: f64,
    /// The time from the start of this frame to the start of the next one (the last frame: its own length), as
    /// the player sees it.
    pub ms: f64,
    /// The time the frame's own work took.
    pub work_ms: f64,
}

/// A trace read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trace {
    /// Every span, in the order of the file.
    pub spans: Vec<Span>,
    /// The threads' names by id.
    pub threads: BTreeMap<u64, String>,
}

/// What the frame times add up to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stats {
    pub frames: usize,
    pub mean_ms: f64,
    pub median_ms: f64,
    /// The time 95 % and 99 % of the frames were within.
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub worst_ms: f64,
    /// Frames longer than 1.5 times the median.
    pub slow: usize,
}

/// A frame that ran long, with the spans that were under way in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Worst {
    pub index: usize,
    pub frame: FrameTime,
    /// The longest spans that overlap it (not the frame span itself), longest first.
    pub spans: Vec<Span>,
}

/// One span name over the whole trace.
#[derive(Clone, Debug, PartialEq)]
pub struct Total {
    pub name: String,
    pub count: usize,
    pub total_ms: f64,
    pub worst_ms: f64,
}

/// The events of a trace file. The game writes a JSON array one event to a line and never closes it (the format
/// allows that, so a run that stops early still loads); a profiler's export is a complete array or an object with
/// `traceEvents`.
pub fn read(text: &str) -> Result<Trace, String> {
    let events: Vec<Value> = match serde_json::from_str::<Value>(text) {
        Ok(Value::Array(a)) => a,
        Ok(Value::Object(mut o)) => match o.remove("traceEvents") {
            Some(Value::Array(a)) => a,
            _ => return Err("not a Chrome trace: no list of events".into()),
        },
        Ok(_) => return Err("not a Chrome trace: not a list of events".into()),
        Err(_) => {
            let mut v = Vec::new();
            for (i, l) in text.lines().enumerate() {
                let l = l.trim().trim_start_matches('[').trim_end_matches(',').trim_end_matches(']').trim();
                if l.is_empty() {
                    continue;
                }
                match serde_json::from_str::<Value>(l) {
                    Ok(e) => v.push(e),
                    // A last line cut short by the game stopping.
                    Err(_) if text.lines().skip(i + 1).all(|r| r.trim().is_empty()) => break,
                    Err(e) => return Err(format!("line {}: {e}", i + 1)),
                }
            }
            v
        }
    };
    let mut t = Trace::default();
    for e in &events {
        let tid = e["tid"].as_u64().unwrap_or(0);
        match e["ph"].as_str() {
            Some("X") => {
                let (Some(name), Some(ts), Some(dur)) = (e["name"].as_str(), e["ts"].as_f64(), e["dur"].as_f64()) else {
                    continue;
                };
                t.spans.push(Span {
                    name: name.to_string(),
                    tid,
                    at_ms: ts / 1000.0,
                    ms: dur / 1000.0,
                    cpu_ms: e["args"]["cpu_ms"].as_f64(),
                });
            }
            Some("M") if e["name"] == "thread_name" => {
                if let Some(n) = e["args"]["name"].as_str() {
                    t.threads.insert(tid, n.to_string());
                }
            }
            _ => {}
        }
    }
    Ok(t)
}

/// The trace as a complete, valid JSON array (`[` … `]`), one event to a line as the game writes them: what a
/// profiler opens. A trace that is already complete comes out the same events in the same order.
pub fn export_text(text: &str) -> Result<String, String> {
    read(text)?;
    let mut lines: Vec<String> = Vec::new();
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Array(a)) => lines.extend(a.iter().map(Value::to_string)),
        Ok(Value::Object(o)) => {
            if let Some(Value::Array(a)) = o.get("traceEvents") {
                lines.extend(a.iter().map(Value::to_string));
            }
        }
        _ => {
            for l in text.lines() {
                let l = l.trim().trim_start_matches('[').trim_end_matches(',').trim_end_matches(']').trim();
                if let Ok(v) = serde_json::from_str::<Value>(l) {
                    lines.push(v.to_string());
                }
            }
        }
    }
    Ok(format!("[\n{}\n]\n", lines.join(",\n")))
}

impl Trace {
    /// The frames drawn, in order.
    pub fn frames(&self) -> Vec<FrameTime> {
        let mut f: Vec<&Span> = self.spans.iter().filter(|s| s.name == FRAME).collect();
        f.sort_by(|a, b| a.at_ms.total_cmp(&b.at_ms));
        f.iter()
            .enumerate()
            .map(|(i, s)| FrameTime {
                at_ms: s.at_ms,
                ms: f.get(i + 1).map_or(s.ms, |n| n.at_ms - s.at_ms),
                work_ms: s.ms,
            })
            .collect()
    }

    /// The end of the last span, ms.
    pub fn length_ms(&self) -> f64 {
        self.spans.iter().map(Span::end_ms).fold(0.0, f64::max)
    }

    /// The frame times' numbers (none: all zero).
    pub fn stats(&self) -> Stats {
        stats(&self.frames())
    }

    /// The `n` longest frames, longest first, each with what ran in it.
    pub fn worst(&self, n: usize) -> Vec<Worst> {
        let frames = self.frames();
        let mut order: Vec<usize> = (0..frames.len()).collect();
        order.sort_by(|&a, &b| frames[b].ms.total_cmp(&frames[a].ms).then(a.cmp(&b)));
        order
            .into_iter()
            .take(n)
            .map(|i| {
                let f = frames[i];
                let mut spans: Vec<Span> = self
                    .spans
                    .iter()
                    .filter(|s| s.name != FRAME && s.at_ms < f.at_ms + f.ms && s.end_ms() > f.at_ms)
                    .cloned()
                    .collect();
                spans.sort_by(|a, b| b.ms.total_cmp(&a.ms).then(a.at_ms.total_cmp(&b.at_ms)));
                spans.truncate(5);
                Worst { index: i, frame: f, spans }
            })
            .collect()
    }

    /// Each span name's count, total and worst time, the largest total first (the frame span left out).
    pub fn totals(&self) -> Vec<Total> {
        let mut by: BTreeMap<&str, Total> = BTreeMap::new();
        for s in self.spans.iter().filter(|s| s.name != FRAME) {
            let t = by.entry(&s.name).or_insert_with(|| Total { name: s.name.clone(), count: 0, total_ms: 0.0, worst_ms: 0.0 });
            t.count += 1;
            t.total_ms += s.ms;
            t.worst_ms = t.worst_ms.max(s.ms);
        }
        let mut v: Vec<Total> = by.into_values().collect();
        v.sort_by(|a, b| b.total_ms.total_cmp(&a.total_ms).then_with(|| a.name.cmp(&b.name)));
        v
    }

    /// The spans of one thread, in start order.
    pub fn thread_spans(&self, tid: u64) -> Vec<&Span> {
        let mut v: Vec<&Span> = self.spans.iter().filter(|s| s.tid == tid && s.name != FRAME).collect();
        v.sort_by(|a, b| a.at_ms.total_cmp(&b.at_ms));
        v
    }
}

/// The numbers of a list of frame times.
pub fn stats(frames: &[FrameTime]) -> Stats {
    if frames.is_empty() {
        return Stats::default();
    }
    let mut v: Vec<f64> = frames.iter().map(|f| f.ms).collect();
    v.sort_by(f64::total_cmp);
    let at = |q: f64| v[((v.len() as f64 * q) as usize).min(v.len() - 1)];
    let median = at(0.5);
    Stats {
        frames: v.len(),
        mean_ms: v.iter().sum::<f64>() / v.len() as f64,
        median_ms: median,
        p95_ms: at(0.95),
        p99_ms: at(0.99),
        worst_ms: *v.last().unwrap(),
        slow: v.iter().filter(|m| **m > median * 1.5).count(),
    }
}

/// A fixed trace for tests and for the shots: `frames` frames of about `ms` each with one long frame at index
/// `hitch`, spans on a second thread.
#[doc(hidden)]
pub fn sample(frames: usize, ms: f64, hitch: usize) -> String {
    let mut o = String::from("[\n");
    o.push_str("{\"name\":\"thread_name\",\"ph\":\"M\",\"pid\":1,\"tid\":1,\"args\":{\"name\":\"main\"}},\n");
    o.push_str("{\"name\":\"thread_name\",\"ph\":\"M\",\"pid\":1,\"tid\":2,\"args\":{\"name\":\"world loader\"}},\n");
    let mut at = 0.0;
    for i in 0..frames {
        let len = if i == hitch { ms * 6.0 } else { ms };
        o.push_str(&format!("{{\"name\":\"frame\",\"ph\":\"X\",\"pid\":1,\"tid\":1,\"ts\":{:.1},\"dur\":{:.1},\"args\":{{\"cpu_ms\":{:.3}}}}},\n", at * 1000.0, len * 0.6 * 1000.0, len * 0.5));
        if i == hitch {
            o.push_str(&format!("{{\"name\":\"kept world ahead\",\"ph\":\"X\",\"pid\":1,\"tid\":2,\"ts\":{:.1},\"dur\":{:.1}}},\n", at * 1000.0, len * 0.8 * 1000.0));
        }
        at += len;
    }
    o.push_str("{\"name\":\"drive_in\",\"ph\":\"X\",\"pid\":1,\"tid\":1,\"ts\":0.0,\"dur\":1500.0},\n");
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_are_the_gaps_and_the_worst_has_what_ran_in_it() {
        let t = read(&sample(100, 16.0, 40)).unwrap();
        assert_eq!(t.threads.get(&2).map(String::as_str), Some("world loader"));
        let f = t.frames();
        assert_eq!(f.len(), 100);
        assert!((f[0].ms - 16.0).abs() < 1e-6 && (f[0].work_ms - 9.6).abs() < 1e-6);
        assert!((f[40].ms - 96.0).abs() < 1e-6);
        let s = t.stats();
        assert_eq!((s.frames, s.slow), (100, 1));
        assert!((s.worst_ms - 96.0).abs() < 1e-6 && (s.median_ms - 16.0).abs() < 1e-6);
        let w = t.worst(3);
        assert_eq!(w[0].index, 40);
        assert_eq!(w[0].spans[0].name, "kept world ahead");
        assert_eq!(w.len(), 3);
        let tot = t.totals();
        assert_eq!(tot[0].name, "kept world ahead");
        assert_eq!((tot[1].name.as_str(), tot[1].count), ("drive_in", 1));
    }

    #[test]
    fn a_trace_the_game_stopped_writing_still_reads_and_exports_as_valid_json() {
        // The game never closes the array; a last line may be cut short.
        let cut = format!("{}{{\"name\":\"frame\",\"ph\":\"X\",\"pi", sample(5, 16.0, 99));
        assert_eq!(read(&cut).unwrap().frames().len(), 5);
        let out = export_text(&cut).unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v.as_array().unwrap().len(), 8);
        // A complete trace, and the wrapped form, read the same.
        assert_eq!(read(&out).unwrap(), read(&cut).unwrap());
        let wrapped = format!("{{\"traceEvents\":{out}}}");
        assert_eq!(read(&wrapped).unwrap().frames().len(), 5);
        assert_eq!(export_text(&wrapped).unwrap(), out);
        assert!(read("{\"a\":1}").is_err());
        assert!(read("[\n{\"a\":\nnot json,\n{}\n").is_err());
    }

    #[test]
    fn no_frames_gives_zeros() {
        let t = read("[\n{\"name\":\"x\",\"ph\":\"X\",\"pid\":1,\"tid\":1,\"ts\":0,\"dur\":10},\n").unwrap();
        assert_eq!(t.stats(), Stats::default());
        assert!(t.worst(5).is_empty());
        assert_eq!(t.length_ms(), 0.01);
    }
}
