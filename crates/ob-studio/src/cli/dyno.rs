//! `dyno show`: one car's engine and gearbox as the Dyno view of the Data page has them ([`crate::dyno`]).

use serde_json::{Value, json};

use super::{Done, Env, Mod, OK, USAGE, args, fail, open_read};
use crate::dyno::Sheet;

pub(super) fn show(line: &args::Line, env: &Env, m: &Mod) -> Done {
    let (h, _) = match open_read(m) {
        Ok(x) => x,
        Err(d) => return d,
    };
    let (mine, originals) = match super::data::record_inputs(line, env, &h, crate::records::CAR) {
        Ok(x) => x,
        Err(d) => return d,
    };
    let car = line.args.get("car").and_then(Value::as_str).unwrap_or_default();
    let Some(s) = Sheet::new(&originals, &mine, car) else {
        let mut d = fail(USAGE, format!("--car: no car `{car}` (see `data show --kind car`)"));
        d.doc["error"]["reason"] = json!("bad_row");
        return d;
    };
    let steps = line.args.get("steps").and_then(Value::as_u64).map_or(16, |n| n as usize).clamp(4, 200);
    let (now, was) = (s.curve(steps, false), s.curve(steps, true));
    let curve: Vec<Value> = now
        .iter()
        .zip(&was)
        .map(|(n, o)| json!({ "rpm": n.0.round(), "nm": round(n.1), "hp": round(n.2), "original_nm": round(o.1), "original_hp": round(o.2) }))
        .collect();
    let values: Vec<Value> = s
        .shown()
        .into_iter()
        .map(|i| {
            let (lo, hi) = s.range(i);
            let h = &s.handles[i];
            json!({
                "field": h.key, "label": h.label, "unit": h.unit,
                "value": round(s.current[i] * h.scale), "original": round(s.original[i] * h.scale),
                "min": round(lo * h.scale), "max": round(hi * h.scale), "beyond": s.beyond_range(i),
            })
        })
        .collect();
    let gears: Vec<Value> = (1..=s.gears.1)
        .map(|g| {
            let up = s.shift_rpm(g, false);
            json!({
                "gear": g, "shift_rpm": round(up), "original_shift_rpm": round(s.shift_rpm(g, true)),
                "mph_at_shift": round(s.speed_mph(g, up, false)), "original_mph_at_shift": round(s.speed_mph(g, s.shift_rpm(g, true), true)),
            })
        })
        .collect();
    let ((pt_rpm, pt), (pp_rpm, pp)) = s.peaks(false);
    let ((ot_rpm, ot), (op_rpm, op)) = s.peaks(true);
    let mut text = vec![format!(
        "{}: peak torque {pt:.0} N m at {pt_rpm:.0} rpm (original {ot:.0} at {ot_rpm:.0}), peak power {pp:.0} hp at {pp_rpm:.0} rpm (original {op:.0} at {op_rpm:.0}); beyond the original's limits: {}",
        s.name,
        if s.beyond { "on" } else { "off" }
    )];
    text.push("rpm | N m (original) | hp (original)".into());
    for (n, o) in now.iter().zip(&was) {
        text.push(format!("{:.0} | {:.0} ({:.0}) | {:.0} ({:.0})", n.0, n.1, o.1, n.2, o.2));
    }
    for g in &gears {
        text.push(format!(
            "gear {}: shift at {} rpm ({} mph); original {} rpm ({} mph)",
            g["gear"], g["shift_rpm"], g["mph_at_shift"], g["original_shift_rpm"], g["original_mph_at_shift"]
        ));
    }
    for v in &values {
        if v["value"] != v["original"] {
            text.push(format!(
                "{} {} (original {}, range {} to {})",
                v["field"].as_str().unwrap_or(""),
                v["value"],
                v["original"],
                v["min"],
                v["max"]
            ));
        }
    }
    Done {
        code: OK,
        text,
        doc: json!({
            "car": s.name, "beyond_limits": s.beyond, "curve": curve, "values": values, "gears": gears,
            "peak": { "torque_nm": round(pt), "torque_rpm": round(pt_rpm), "power_hp": round(pp), "power_rpm": round(pp_rpm),
                      "original_torque_nm": round(ot), "original_power_hp": round(op) },
        }),
    }
}

fn round(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}
