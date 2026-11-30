//! The dyno: one car's engine and gearbox as curves and numbers (docs/modding/studio.md, "Data"; the Dyno view of
//! the Cars table). The values are the car type record's own fields ([`ob_asset_format::records`]): the nine torque
//! points over idle to maximum rpm, the three rpm values, the gear ratios and the final drives. The game reads the
//! torque points as a line through nine evenly spaced values (`ob_assets::handling::Curve::at`), shifts up 100 rpm
//! under the redline and at the top gear at maximum rpm + 500 (`shift_points`); this page shows exactly that, with
//! the original's values as the base line beside the mod's.
//!
//! * [`Sheet`]: the handles of one car (the values a dyno edits) as the original has them and as the mod makes them,
//!   the range each may take, and what they give (curves, shift points, speeds).
//! * [`nudge`] and [`within`]: an edit by a step, and every edit checked against the range the game's own records use.
//!   A mod that opts in (`beyond_limits`) is held to the record layout's range only.

use ob_asset_format::records::{self as rec, File};

use crate::data::{CellEdit, Refusal};

/// Torque points of a car's curve.
pub const POINTS: usize = 9;
/// Forward gears a record has room for.
pub const GEARS: usize = 6;
/// kW per kN m·rad/s is 1; horsepower per kW.
pub const HP_PER_KW: f64 = 1.341_022;
/// Revolutions per minute per rad/s (the game's constant).
pub const RPM_PER_RAD_S: f64 = 9.549_304;
/// Metres per second in miles per hour.
pub const MPH_PER_MS: f64 = 2.236_936;

/// What a handle is, for the chart and the lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A torque point (`engine.torque.N`).
    Torque(usize),
    Idle,
    Redline,
    Max,
    /// A forward gear's ratio (1 to 6).
    Ratio(usize),
    FinalFront,
    FinalRear,
}

/// One value a dyno edits.
#[derive(Clone, Debug, PartialEq)]
pub struct Handle {
    pub kind: Kind,
    /// The record field.
    pub key: String,
    pub label: String,
    /// The step of one key press; a coarse press is ten times it.
    pub step: f64,
    /// The unit the page shows the value in (torque is shown in N m; the field is in kN m).
    pub unit: &'static str,
    /// The factor from the field's value to the shown one.
    pub scale: f64,
}

/// Every handle of a car, in the order the page walks them.
pub fn handles() -> Vec<Handle> {
    let mut v = Vec::new();
    for i in 0..POINTS {
        v.push(Handle {
            kind: Kind::Torque(i),
            key: format!("engine.torque.{i}"),
            label: format!("Torque {}", i + 1),
            step: 0.001,
            unit: "N m",
            scale: 1000.0,
        });
    }
    for (kind, key, label) in [
        (Kind::Idle, "engine.idle_rpm", "Idle"),
        (Kind::Redline, "engine.redline_rpm", "Redline"),
        (Kind::Max, "engine.max_rpm", "Maximum"),
    ] {
        v.push(Handle { kind, key: key.into(), label: label.into(), step: 50.0, unit: "rpm", scale: 1.0 });
    }
    for g in 1..=GEARS {
        v.push(Handle {
            kind: Kind::Ratio(g),
            key: format!("gearbox.ratio.{g}"),
            label: format!("Gear {g}"),
            step: 0.01,
            unit: "",
            scale: 1.0,
        });
    }
    for (kind, key, label) in [
        (Kind::FinalFront, "gearbox.final_drive_front", "Final drive front"),
        (Kind::FinalRear, "gearbox.final_drive_rear", "Final drive rear"),
    ] {
        v.push(Handle { kind, key: key.into(), label: label.into(), step: 0.01, unit: "", scale: 1.0 });
    }
    v
}

/// The value at `x` of a line through `values` evenly spaced from `x0` to `x1`, as the game reads its curves
/// (`ob_assets::handling::Curve::at`).
pub fn interpolate(values: &[f64], x0: f64, x1: f64, x: f64) -> f64 {
    let n = values.len();
    if n == 0 {
        return 0.0;
    }
    let f = (x - x0) * ((n - 1) as f64 / (x1 - x0));
    if !(f >= 0.0) {
        return values[0];
    }
    let i = f as usize;
    if i >= n - 1 {
        return values[n - 1];
    }
    let t = f - i as f64;
    (1.0 - t) * values[i] + t * values[i + 1]
}

/// One car's values as the original and the mod have them.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub name: String,
    pub handles: Vec<Handle>,
    pub original: Vec<f64>,
    pub current: Vec<f64>,
    /// The range each handle may take while inside what the game's own records use.
    pub limits: Vec<(f64, f64)>,
    /// The range an opt-in is held to: what the record's layout allows, never negative, at most ten times the
    /// game's largest.
    pub hard: Vec<(f64, f64)>,
    /// Forward gears the car has (original and mod's).
    pub gears: (usize, usize),
    /// Rear wheel radius in metres and the share of torque to the rear axle.
    pub radius: f64,
    pub rear_split: f64,
    /// The mod opted in to values beyond the original's range.
    pub beyond: bool,
}

/// The record of `name` among `originals`.
pub fn find<'a>(originals: &'a [Vec<u8>], name: &str) -> Option<&'a Vec<u8>> {
    originals.iter().find(|r| rec::record_name(rec::CAR, r) == name)
}

impl Sheet {
    /// The sheet of car `name`, from the game's records and the mod's overlay file.
    pub fn new(originals: &[Vec<u8>], mine: &File, name: &str) -> Option<Sheet> {
        let record = find(originals, name)?;
        let hs = handles();
        let get = |key: &str| rec::field(rec::CAR, key).expect("a car field");
        let mut changed = record.clone();
        for e in mine.entries.iter().filter(|e| e.record == name) {
            if let Some(f) = rec::field(rec::CAR, &e.field) {
                rec::write(f, &mut changed, e.value);
            }
        }
        let original: Vec<f64> = hs.iter().map(|h| rec::read(get(&h.key), record)).collect();
        let current: Vec<f64> = hs.iter().map(|h| rec::read(get(&h.key), &changed)).collect();
        let limits = hs.iter().map(|h| rec::limits(rec::CAR, &h.key, originals).unwrap_or((0.0, 0.0))).collect();
        let hard = hs
            .iter()
            .map(|h| {
                // Beyond the original's limits still keeps a value a car can run on: never negative, and no more
                // than ten times the largest the game's own cars have.
                let (lo, hi) = get(&h.key).range();
                let big = rec::limits(rec::CAR, &h.key, originals).map_or(0.0, |l| l.1 * 10.0).max(1.0);
                (lo.max(0.0), hi.min(big))
            })
            .collect();
        let gears_of = |r: &[u8]| (rec::read(get("gearbox.gears"), r) as usize).min(GEARS);
        Some(Sheet {
            name: name.to_string(),
            handles: hs,
            original,
            current,
            limits,
            hard,
            gears: (gears_of(record), gears_of(&changed)),
            radius: rec::read(get("wheel.rr.radius"), &changed),
            rear_split: rec::read(get("gearbox.rear_split"), &changed),
            beyond: mine.beyond_limits,
        })
    }

    /// The index of the handle of record field `key`.
    pub fn index(&self, key: &str) -> Option<usize> {
        self.handles.iter().position(|h| h.key == key)
    }

    fn at(&self, values: &[f64], k: Kind) -> f64 {
        self.handles.iter().position(|h| h.kind == k).map_or(0.0, |i| values[i])
    }

    /// The handles the page shows for this car: the torque points, the rpm values, the gears the car has, the final
    /// drives (a gear beyond the car's last has no ratio to edit).
    pub fn shown(&self) -> Vec<usize> {
        (0..self.handles.len())
            .filter(|&i| !matches!(self.handles[i].kind, Kind::Ratio(g) if g > self.gears.1))
            .collect()
    }

    /// The nine torque points (kN m) of the original or the mod.
    pub fn torque(&self, original: bool) -> Vec<f64> {
        let v = if original { &self.original } else { &self.current };
        (0..POINTS).map(|i| v[i]).collect()
    }

    /// Idle, redline and maximum rpm.
    pub fn rpm(&self, original: bool) -> (f64, f64, f64) {
        let v = if original { &self.original } else { &self.current };
        (self.at(v, Kind::Idle), self.at(v, Kind::Redline), self.at(v, Kind::Max))
    }

    /// Torque (N m) at `rpm`.
    pub fn torque_nm(&self, rpm: f64, original: bool) -> f64 {
        let (idle, _, max) = self.rpm(original);
        interpolate(&self.torque(original), idle, max, rpm) * 1000.0
    }

    /// Power (hp) at `rpm`: torque × angular speed.
    pub fn power_hp(&self, rpm: f64, original: bool) -> f64 {
        self.torque_nm(rpm, original) / 1000.0 * rpm / RPM_PER_RAD_S * HP_PER_KW
    }

    /// The curve as `(rpm, N m, hp)` over idle to maximum rpm in `n` steps.
    pub fn curve(&self, n: usize, original: bool) -> Vec<(f64, f64, f64)> {
        let (idle, _, max) = self.rpm(original);
        (0..=n)
            .map(|i| {
                let rpm = idle + (max - idle) * i as f64 / n.max(1) as f64;
                (rpm, self.torque_nm(rpm, original), self.power_hp(rpm, original))
            })
            .collect()
    }

    /// The peak of the curve: `(rpm, N m)` and `(rpm, hp)`.
    pub fn peaks(&self, original: bool) -> ((f64, f64), (f64, f64)) {
        let c = self.curve(200, original);
        let best = |f: fn(&(f64, f64, f64)) -> f64| {
            c.iter().max_by(|a, b| f(a).total_cmp(&f(b))).map(|p| (p.0, f(p))).unwrap_or((0.0, 0.0))
        };
        (best(|p| p.1), best(|p| p.2))
    }

    /// The up-shift rpm of forward gear `gear` (1-based): 100 under the redline, the top gear at maximum + 500.
    pub fn shift_rpm(&self, gear: usize, original: bool) -> f64 {
        let (_, red, max) = self.rpm(original);
        let top = if original { self.gears.0 } else { self.gears.1 };
        if gear >= top { max + 500.0 } else { red - 100.0 }
    }

    /// The speed in mph at `rpm` in forward gear `gear`.
    pub fn speed_mph(&self, gear: usize, rpm: f64, original: bool) -> f64 {
        let v = if original { &self.original } else { &self.current };
        let ratio = self.at(v, Kind::Ratio(gear));
        let fd = self.rear_split * self.at(v, Kind::FinalRear) + (1.0 - self.rear_split) * self.at(v, Kind::FinalFront);
        if ratio.abs() < 1e-6 || fd.abs() < 1e-6 {
            return 0.0;
        }
        rpm / (RPM_PER_RAD_S * ratio * fd) * self.radius * MPH_PER_MS
    }

    /// The range edits are held to: the game's own, or with the opt-in the record layout's.
    pub fn range(&self, i: usize) -> (f64, f64) {
        if self.beyond { self.hard[i] } else { self.limits[i] }
    }

    /// Whether the mod's value is outside the range the game's own records use.
    pub fn beyond_range(&self, i: usize) -> bool {
        let (lo, hi) = self.limits[i];
        self.current[i] < lo - 1e-9 || self.current[i] > hi + 1e-9
    }

    /// The value after `steps` key steps (a coarse step is ten), held to the range, as an edit of this car.
    pub fn nudge(&self, i: usize, steps: f64, coarse: bool) -> Option<CellEdit> {
        let h = self.handles.get(i)?;
        let step = h.step * if coarse { 10.0 } else { 1.0 };
        self.set_value(i, self.current[i] + steps * step)
    }

    /// `value` (the field's unit) held to the range of handle `i`.
    pub fn clamp(&self, i: usize, value: f64) -> f64 {
        let (lo, hi) = self.range(i);
        (value.clamp(lo, hi) * 1e6).round() / 1e6
    }

    /// An edit that puts handle `i` at `value` (the field's own unit), held to the range (pinned at its end).
    pub fn set_value(&self, i: usize, value: f64) -> Option<CellEdit> {
        let h = self.handles.get(i)?;
        let (lo, hi) = self.range(i);
        let v = ((value.clamp(lo, hi)) * 1e6).round() / 1e6;
        let v = v.clamp(lo, hi);
        let f = rec::field(rec::CAR, &h.key)?;
        Some(CellEdit { key: format!("car:{}", self.name), field: f.key.as_str(), text: rec::text_of(f, v) })
    }

    /// A value as the page shows it (N m for torque).
    pub fn shown_value(&self, i: usize, v: f64) -> String {
        let h = &self.handles[i];
        let x = v * h.scale;
        match h.unit {
            "rpm" | "N m" => format!("{x:.0}"),
            _ => format!("{x:.3}"),
        }
    }

    /// A typed value (in the shown unit) as an edit, refused outside the range.
    pub fn typed(&self, i: usize, text: &str) -> Result<CellEdit, String> {
        let h = &self.handles[i];
        let x: f64 = text.trim().replace(',', ".").parse().map_err(|_| format!("`{text}` is not a number"))?;
        let v = x / h.scale;
        let (lo, hi) = self.range(i);
        if v < lo - 1e-9 || v > hi + 1e-9 {
            return Err(self.outside(i, x, lo, hi));
        }
        self.set_value(i, v).ok_or_else(|| "no such value".to_string())
    }

    fn outside(&self, i: usize, shown: f64, lo: f64, hi: f64) -> String {
        let h = &self.handles[i];
        let f = |v: f64| self.shown_value(i, v);
        if self.beyond {
            format!("{} {shown} is outside what the record allows ({} to {})", h.label, f(lo), f(hi))
        } else {
            format!(
                "{} {shown} is beyond the game's own values ({} to {}); turn on Beyond the original's limits to go further",
                h.label,
                f(lo),
                f(hi)
            )
        }
    }
}

/// `edits` of one overlay file checked against the range the game's own records use (a mod that opted in is held to
/// the layout's range only, which [`File::set`] checks as it writes). Every refusal, or none.
pub fn within(file: &File, originals: &[Vec<u8>], edits: &[CellEdit]) -> Result<(), Vec<Refusal>> {
    if file.beyond_limits || file.kind != rec::CAR {
        return Ok(());
    }
    let mut bad = Vec::new();
    for e in edits {
        let name = e.key.strip_prefix("car:").unwrap_or(&e.key);
        let Some(f) = rec::field(rec::CAR, e.field) else { continue };
        let (Ok(v), Some((lo, hi))) = (rec::parse_text(f, &e.text), rec::limits(rec::CAR, e.field, originals)) else {
            continue;
        };
        if v < lo || v > hi {
            bad.push(Refusal {
                row: e.key.clone(),
                column: f.label.clone(),
                why: format!(
                    "{} is beyond the game's own values ({} to {}) for {name}; turn on Beyond the original's limits to go further",
                    rec::text_of(f, v),
                    rec::text_of(f, lo),
                    rec::text_of(f, hi)
                ),
            });
        }
    }
    if bad.is_empty() { Ok(()) } else { Err(bad) }
}

/// The overlay with the opt-in set or taken back.
pub fn set_beyond(file: &File, on: bool) -> File {
    let mut f = file.clone();
    f.beyond_limits = on;
    f
}

/// The names of the cars in `originals`.
pub fn names(originals: &[Vec<u8>]) -> Vec<String> {
    originals.iter().map(|r| rec::record_name(rec::CAR, r)).collect()
}

#[cfg(test)]
#[path = "dyno_tests.rs"]
mod tests;
