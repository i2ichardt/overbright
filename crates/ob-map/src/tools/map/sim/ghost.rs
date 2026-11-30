//! A recorded run as a ghost: the player's car of a run file, put back where it was at each tick of a test race
//! (docs/modding/studio.md, "Runs"). It only reads the file: nothing here is written back into the game's own
//! run, so a race with a ghost steps and hashes exactly as one without.
//!
//! A ghost follows the race clock of the race it is shown in (the run's own clock, negative before the green),
//! or, in free roam, the count of ticks since the start; the game steps the clock in whole 60 Hz ticks whatever the
//! display rate, so the ghost is at the same recorded tick at 30, 60, 120 or 200 frames a second, and the picture
//! between two ticks is the poses blended by the frame's share.

use glam::Mat4;

use super::complete::{RunInfo, check_complete};
use super::format::{CarLook, CarSample, Header, Line};

/// The longest a recorded clock may differ from the race's and still be the same tick (s): half a tick.
const SAME_TICK: f32 = 0.5 / 60.0;

/// One tick of the ghost's car.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub tick: u64,
    /// The race clock of the tick.
    pub time: f32,
    pub car: CarSample,
}

/// The player's car of a complete run: what a ghost needs.
#[derive(Clone, Debug)]
pub struct GhostRun {
    pub header: Header,
    pub info: RunInfo,
    /// The car's name.
    pub name: String,
    /// The car's look (its last).
    pub look: CarLook,
    /// Its tick by tick poses: the race clock and the pose. The frames before the clock was set back (the start
    /// scene sets it once the grid is loaded) are left out, so the times only rise.
    pub poses: Vec<Pose>,
}

impl GhostRun {
    /// Read a run file's text: refused, with the reasons in words, when the run is not complete
    /// ([`check_complete`]) or has no player's car.
    pub fn read(text: &str) -> Result<GhostRun, String> {
        let info = check_complete(text).map_err(|r| r.to_string())?;
        let mut name = String::new();
        let mut look: Option<CarLook> = None;
        let mut poses: Vec<Pose> = Vec::new();
        for l in text.lines() {
            match Line::parse(l) {
                Ok(Some(Line::Car(c))) if c.id == 0 => name = c.name,
                Ok(Some(Line::Look(k))) if k.id == 0 => look = Some(k),
                Ok(Some(Line::Frame(f))) => {
                    if let Some(c) = f.cars.iter().find(|c| c.id == 0) {
                        if poses.last().is_some_and(|p| f.time < p.time) {
                            poses.clear();
                        }
                        poses.push(Pose { tick: f.tick, time: f.time, car: *c });
                    }
                }
                _ => {}
            }
        }
        let look = look.ok_or("the player's car has no look")?;
        Ok(GhostRun { header: info.header.clone(), info, name, look, poses })
    }

    /// Whether this run can be raced against in a test of `race` (a custom race's id; None: free roam) on
    /// `track`: the same race and track, nothing else is meant by "the same course".
    pub fn fits(&self, race: Option<&str>, track: Option<u16>) -> Result<(), String> {
        let mine = (!self.header.race.is_empty()).then_some(self.header.race.as_str());
        if mine != race {
            let word = |r: Option<&str>| r.map_or("free roam".to_string(), |r| format!("race {r}"));
            return Err(format!("the run is of {}, this test is {}", word(mine), word(race)));
        }
        if let Some(t) = track
            && self.header.track != 0
            && self.header.track != t
        {
            return Err(format!("the run is on track {}, this test is on track {t}", self.header.track));
        }
        Ok(())
    }
}

/// A ghost being shown: the run and the tick it is at.
#[derive(Clone, Debug)]
pub struct Ghost {
    pub run: GhostRun,
    /// The ticks stepped without a race clock (free roam).
    steps: u64,
    /// The pose index of the last step and the one before it.
    prev: Option<usize>,
    cur: Option<usize>,
}

impl Ghost {
    pub fn new(run: GhostRun) -> Ghost {
        Ghost { run, steps: 0, prev: None, cur: None }
    }

    /// Back to before the first tick (the test run starts over).
    pub fn restart(&mut self) {
        self.steps = 0;
        self.prev = None;
        self.cur = None;
    }

    /// One update of the test: in a race with its clock after the update (`Some`), in free roam none. The ghost
    /// goes to the recorded tick of that clock (nowhere before the run began or after it ended).
    pub fn step(&mut self, clock: Option<f32>) {
        let p = &self.run.poses;
        let at = match clock {
            Some(t) => {
                let k = p.partition_point(|x| x.time <= t + SAME_TICK);
                // Past the last recorded tick the ghost has finished its run.
                k.checked_sub(1).filter(|&i| i + 1 < p.len() || t - p[i].time <= SAME_TICK)
            }
            None => {
                let i = self.steps as usize;
                self.steps += 1;
                Some(i).filter(|&i| i < p.len())
            }
        };
        self.prev = self.cur.filter(|_| at.is_some());
        self.cur = at;
    }

    /// The recorded tick the ghost is at, if it is shown.
    pub fn tick(&self) -> Option<u64> {
        self.cur.map(|i| self.run.poses[i].tick)
    }

    /// The pose at the last step.
    pub fn pose(&self) -> Option<&CarSample> {
        self.cur.map(|i| &self.run.poses[i].car)
    }

    /// The pose `alpha` of the way from the tick before to the last one (the frame's share between updates).
    pub fn pose_at(&self, alpha: f32) -> Option<CarSample> {
        let c = self.pose()?;
        match self.prev {
            Some(p) if p + 1 == self.cur? => Some(CarSample::lerp(&self.run.poses[p].car, c, alpha.clamp(0.0, 1.0))),
            _ => Some(*c),
        }
    }

    /// Car space to world for a pose.
    pub fn transform(s: &CarSample) -> Mat4 {
        Mat4::from_rotation_translation(s.rotation, s.position)
    }
}

#[cfg(test)]
mod tests {
    use super::super::complete::tests::run_text;
    use super::*;

    fn ghost(ticks: u64) -> Ghost {
        Ghost::new(GhostRun::read(&run_text(ticks, true, Some("finish"))).unwrap())
    }

    #[test]
    fn a_ghost_is_where_its_run_was_at_every_tick() {
        let run = GhostRun::read(&run_text(200, true, Some("finish"))).unwrap();
        let mut g = Ghost::new(run.clone());
        for (k, p) in run.poses.iter().enumerate() {
            // The race's clock as the game steps it: whole ticks of 1/60 s from the start scene's -3 s.
            g.step(Some(-3.0 + k as f32 / 60.0));
            assert_eq!(g.tick(), Some(k as u64));
            assert_eq!(g.pose().unwrap().position, p.car.position, "tick {k}");
            assert_eq!(g.pose_at(1.0).unwrap().position, p.car.position);
        }
        g.step(Some(-3.0 + 200.0 / 60.0));
        assert_eq!(g.tick(), None, "after its last tick the ghost is gone");
    }

    #[test]
    fn a_ghost_is_the_same_at_any_frame_rate() {
        // The game updates at 60 Hz whatever the display rate; each frame only blends by its share.
        let at_rate = |fps: f32| {
            let mut g = ghost(240);
            let mut shown = Vec::new();
            let (mut tick, mut t) = (0u32, 0.0f32);
            while t < 2.0 {
                // Updates due by this frame.
                let due = (t * 60.0).floor() as u32;
                while tick <= due {
                    g.step(Some(-3.0 + tick as f32 / 60.0));
                    tick += 1;
                }
                let alpha = t * 60.0 - due as f32;
                shown.push((t, g.pose_at(alpha).unwrap().position));
                t += 1.0 / fps;
            }
            shown
        };
        let a = at_rate(30.0);
        for fps in [60.0, 120.0, 200.0] {
            for (t, p) in at_rate(fps) {
                // A frame at a time both rates drew is at the same place (within a tick's blend).
                if let Some((_, q)) = a.iter().find(|(u, _)| (u - t).abs() < 1e-4) {
                    assert!((p - *q).length() < 1e-3, "{fps} fps at {t}: {p} vs {q}");
                }
            }
        }
    }

    #[test]
    fn free_roam_counts_updates() {
        let mut g = ghost(5);
        for k in 0..5u64 {
            g.step(None);
            assert_eq!(g.tick(), Some(k));
        }
        g.step(None);
        assert_eq!(g.tick(), None);
        g.restart();
        g.step(None);
        assert_eq!(g.tick(), Some(0));
    }

    #[test]
    fn a_ghost_fits_only_its_own_race() {
        let run = GhostRun::read(&run_text(5, false, Some("finish"))).unwrap();
        assert!(run.fits(Some("dock"), Some(4014)).is_ok());
        assert!(run.fits(Some("harbour"), None).unwrap_err().contains("race dock"));
        assert!(run.fits(None, None).unwrap_err().contains("free roam"));
        assert!(run.fits(Some("dock"), Some(4010)).unwrap_err().contains("track 4014"));
    }

    #[test]
    fn an_incomplete_run_gives_no_ghost() {
        let e = GhostRun::read(&run_text(5, true, None)).unwrap_err();
        assert!(e.contains("no end line"), "{e}");
    }
}
