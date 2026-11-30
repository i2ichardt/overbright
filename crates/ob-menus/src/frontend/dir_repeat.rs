//! The front end's held-direction repeat (FEngine_ProcessPad 0x54D4C0's
//! direction pass, with the pad-state step 0x504FA0 and the package
//! manager 0x558C10 around it; docs/formats/front-end.md "Held directions
//! repeat").
//!
//! **Traced** (disassembly and REA decompile of SPEED2.EXE):
//! - 0x558C10 gets the tick's package ms `_ftol(f32 0x865194 × 1200)`
//!   (0x5662D0; 20, 19, 20 per 1/60 s tick, 40 per 1/30 s scene tick) and
//!   polls each FE pad (the keyboard and every controller) into its
//!   0x88-byte state with 0x504FA0: previous mask = current, current = the
//!   poll, and for every bit held now a counter (+8 + 4·bit) that is set
//!   to 0 on the press and grows by the ms on every later poll it stays
//!   held.
//! - 0x54D4C0's direction pass walks the eight entries of 0x7F7CFC in
//!   order: the four pairs (Up+Left, Up+Right, Down+Left, Down+Right, the
//!   diagonal messages, which no code compares) and then Up, Down, Left,
//!   Right (bits 0..3; messages 0x72619778, 0x911C0A4B, 0x9120409E,
//!   0xB5971BF1 from 0x7F7C90). An entry's held time is the smallest
//!   counter of its bits (0 unless every bit was held on both polls); its
//!   limit is 0x140 = 320 ms, or 0x140 − 0xC8 = 120 ms while the entry's
//!   repeat bit (+0x2C) is set. At or past the limit the entry's message
//!   goes out, its repeat bit is set (+0x30) and its bits are consumed by
//!   the limit; a press with no held time sends it too; a held time of 0
//!   without a press clears the repeat bit. The first entry that sends
//!   ends the pass (one direction message a poll).
//! - Back in 0x558C10 every pad's counter of a consumed bit drops by the
//!   limit (to 0 at most, 0x558D3F), and +0x2C takes +0x30.
//!
//! So a held direction sends its press, again 320 package ms later, and
//! then every 120 package ms: at 60 Hz the 16th or 17th tick after the
//! press, then every 6th or 7th (0.27 s, then 0.1 s apart). The steps
//! count the tick's package ms, so the times are the same at any frame
//! rate.
//!
//! The press itself stays with the key's own event (the clone delivers
//! every press, also one let go inside a tick); this model only adds the
//! repeats. The keyboard and the controllers are folded into one held
//! set (**inferred** difference: the original keeps a counter per device
//! and takes the largest, which differs only when two devices hold the
//! same direction).

/// The first repeat's limit (0x54DCA2: 0x140 package ms).
pub const FIRST_MS: u32 = 0x140;
/// The later repeats' limit (0x140 + 0xFFFFFF38: 120 package ms).
pub const REPEAT_MS: u32 = 0x140 - 0xC8;

/// A direction: Up, Down, Left, Right (FE pad bits 0..3).
pub type Dirs = [bool; 4];

/// 0x7F7CFC: the entries' bits (the second one 0xFF for a single bit).
const ENTRIES: [(usize, Option<usize>); 8] =
    [(0, Some(2)), (0, Some(3)), (1, Some(2)), (1, Some(3)), (0, None), (2, None), (1, None), (3, None)];

/// The repeat state: the pad state's counters and masks, FEngine's +0x2C
/// / +0x30 repeat bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirRepeat {
    held: Dirs,
    prev: Dirs,
    count: [u32; 4],
    /// +0x2C: the repeat bits the limits read.
    repeating: [bool; 8],
    /// +0x30: the repeat bits as this pass leaves them.
    next: [bool; 8],
}

impl DirRepeat {
    /// One poll (one tick's 0x558C10): the directions held now and the
    /// tick's package ms. Returns the direction (0..3: Up, Down, Left,
    /// Right) a repeat sends this tick; a press, a diagonal entry and
    /// nothing give None.
    pub fn step(&mut self, now: Dirs, ms: u32) -> Option<usize> {
        // 0x504FA0.
        self.prev = self.held;
        self.held = now;
        for b in 0..4 {
            if now[b] {
                self.count[b] = if self.prev[b] { self.count[b].saturating_add(ms) } else { 0 };
            }
        }
        // 0x54D4C0's direction pass.
        let kept = |b: usize| if self.held[b] && self.prev[b] { self.count[b] } else { 0 };
        let pressed = |b: usize| self.held[b] && !self.prev[b];
        let mut sent = None;
        for (e, &(a, b)) in ENTRIES.iter().enumerate() {
            let (time, press) = match b {
                Some(b) => (kept(a).min(kept(b)), pressed(a) && pressed(b)),
                None => (kept(a), pressed(a)),
            };
            let limit = if self.repeating[e] { REPEAT_MS } else { FIRST_MS };
            if time >= limit {
                self.next[e] = true;
            } else if press && time == 0 {
                // The press: sent with the key's own event.
            } else {
                if time == 0 {
                    self.next[e] = false;
                }
                continue;
            }
            sent = Some((e, limit, time >= limit));
            break;
        }
        // 0x558D00..0x558D8C: the consumed bits drop by the limit, +0x2C = +0x30.
        let mut out = None;
        if let Some((e, limit, repeat)) = sent {
            let (a, b) = ENTRIES[e];
            for bit in std::iter::once(a).chain(b) {
                self.count[bit] = self.count[bit].saturating_sub(limit);
            }
            if repeat && b.is_none() {
                out = Some(a);
            }
        }
        self.repeating = self.next;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ticks (from the press at tick 0) a held direction repeats on,
    /// with each tick's package ms from `ms`.
    fn repeats(ms: impl Fn(u64) -> u32, ticks: u64, dir: usize) -> Vec<u64> {
        let mut r = DirRepeat::default();
        let mut held = [false; 4];
        held[dir] = true;
        (0..ticks).filter(|&t| r.step(held, ms(t)) == Some(dir)).collect()
    }

    #[test]
    fn a_held_direction_repeats_after_320_then_every_120_ms() {
        // A steady 20 ms a tick: 320 / 20 = 16 ticks, then 120 / 20 = 6.
        assert_eq!(repeats(|_| 20, 60, 3), vec![16, 22, 28, 34, 40, 46, 52, 58]);
        // 40 ms scene ticks: the 8th, then every 3rd.
        assert_eq!(repeats(|_| 40, 30, 2), vec![8, 11, 14, 17, 20, 23, 26, 29]);
        // The press itself sends nothing here (its key event does).
        let mut r = DirRepeat::default();
        assert_eq!(r.step([true, false, false, false], 20), None);
    }

    #[test]
    fn the_remainder_carries_over() {
        // 19 ms ticks: 17 × 19 = 323 ≥ 320 leaves 3; 3 + 7 × 19 = 136 ≥ 120
        // leaves 16; 16 + 6 × 19 = 130 ≥ 120.
        let got = repeats(|_| 19, 40, 1);
        assert_eq!(&got[..3], &[17, 24, 30]);
    }

    #[test]
    fn letting_go_starts_over() {
        let mut r = DirRepeat::default();
        let right = [false, false, false, true];
        let fired: Vec<u64> = (0..40u64).filter(|_| r.step(right, 20) == Some(3)).collect();
        assert_eq!(&fired[..2], &[16, 22]);
        r.step([false; 4], 20);
        let again: Vec<u64> = (0..20u64).filter(|_| r.step(right, 20) == Some(3)).collect();
        assert_eq!(again, vec![16], "the first repeat waits 320 ms again");
    }

    #[test]
    fn two_directions_held_send_the_diagonal() {
        // Up and Left pressed together: the pair entry 0 takes the
        // repeats (a message no screen reacts to); neither single repeats.
        let mut r = DirRepeat::default();
        let fired: Vec<Option<usize>> = (0..60).map(|_| r.step([true, false, true, false], 20)).collect();
        assert!(fired.iter().all(|f| f.is_none()));
    }
}
