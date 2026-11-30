use super::*;
use ob_asset_format::records as rec;

fn set(r: &mut [u8], key: &str, v: f64) {
    rec::write(rec::field(rec::CAR, key).unwrap(), r, v);
}

fn car(name: &str, scale: f64) -> Vec<u8> {
    let mut r = vec![0u8; rec::CAR_SIZE];
    r[..name.len()].copy_from_slice(name.as_bytes());
    set(&mut r, "engine.idle_rpm", 900.0);
    set(&mut r, "engine.redline_rpm", 7000.0 * scale);
    set(&mut r, "engine.max_rpm", 7600.0 * scale);
    for i in 0..POINTS {
        set(&mut r, &format!("engine.torque.{i}"), (0.10 + 0.02 * i as f64) * scale);
    }
    set(&mut r, "gearbox.gears", 5.0);
    for g in 1..=5 {
        set(&mut r, &format!("gearbox.ratio.{g}"), (4.0 - 0.6 * g as f64) * scale);
    }
    set(&mut r, "gearbox.final_drive_rear", 3.5);
    set(&mut r, "gearbox.final_drive_front", 3.5);
    set(&mut r, "gearbox.rear_split", 1.0);
    set(&mut r, "wheel.rr.radius", 0.32);
    r
}

fn cars() -> Vec<Vec<u8>> {
    vec![car("AAA", 1.0), car("BBB", 1.2)]
}

#[test]
fn the_curve_and_shift_points_are_the_games() {
    let orig = cars();
    let s = Sheet::new(&orig, &File::new(rec::CAR), "AAA").unwrap();
    let h = ob_assets::handling::parse_handling(&orig[0]);
    for rpm in [500.0, 900.0, 1234.5, 4000.0, 7599.0, 9000.0] {
        let game = f64::from(h.engine.torque.at(rpm as f32)) * 1000.0;
        assert!((s.torque_nm(rpm, true) - game).abs() < 1e-3, "{rpm}: {} vs {game}", s.torque_nm(rpm, true));
    }
    let (up, _) = ob_assets::handling::shift_points(&h);
    for g in 1..=5 {
        assert!((s.shift_rpm(g, true) - f64::from(up[g + 1])).abs() < 1e-3, "gear {g}");
    }
}

#[test]
fn the_mods_values_sit_beside_the_originals_and_edits_stay_in_the_games_range() {
    let orig = cars();
    let mut mine = File::new(rec::CAR);
    mine.set("AAA", "engine.torque.4", 0.2, Some(0.18)).unwrap();
    let s = Sheet::new(&orig, &mine, "AAA").unwrap();
    assert_eq!((s.original[4], s.current[4]), (0.18_f32 as f64, 0.2_f32 as f64));
    // The range is what the two cars use: 0.18 to 0.216.
    let (lo, hi) = s.limits[4];
    assert!((lo - 0.18).abs() < 1e-6 && (hi - 0.216).abs() < 1e-6, "{lo} {hi}");
    let up = s.nudge(4, 100.0, true).unwrap();
    assert_eq!(up.text, "0.216");
    assert!(s.typed(4, "300").is_err(), "300 N m is beyond");
    assert!(s.typed(4, "210").is_ok());
    // Beyond is a separate opt-in: the same edit is refused, then taken.
    let edit = CellEdit { key: "car:AAA".into(), field: "engine.torque.4", text: "0.3".into() };
    assert_eq!(within(&mine, &orig, &[edit.clone()]).unwrap_err().len(), 1);
    let on = set_beyond(&mine, true);
    assert!(within(&on, &orig, &[edit]).is_ok());
    let s = Sheet::new(&orig, &on, "AAA").unwrap();
    assert!(s.typed(4, "300").is_ok());
    assert!(s.typed(4, "9000000").is_err(), "even the opt-in has an end");
}

#[test]
fn power_is_torque_times_speed_and_gears_say_their_speed() {
    let orig = cars();
    let s = Sheet::new(&orig, &File::new(rec::CAR), "AAA").unwrap();
    let hp = s.power_hp(6000.0, true);
    let want = s.torque_nm(6000.0, true) / 1000.0 * 6000.0 * std::f64::consts::TAU / 60.0 * HP_PER_KW;
    assert!((hp - want).abs() / want < 1e-4);
    assert!(s.speed_mph(1, 7000.0, true) < s.speed_mph(2, 7000.0, true));
    assert_eq!(s.shown().len(), 9 + 3 + 5 + 2);
}

#[test]
fn the_opt_in_is_a_file_value_and_a_history_item() {
    let f = set_beyond(&File::new(rec::CAR), true);
    let text = crate::records::write(&f);
    assert!(text.contains("beyond_limits = true"));
    assert!(crate::records::read(rec::CAR, &text).unwrap().beyond_limits);
    let items = crate::records::items(rec::CAR, &text).unwrap();
    assert_eq!(crate::records::join(rec::CAR, &items).unwrap(), text);
    assert_eq!(crate::records::write(&File::new(rec::CAR)), "");
}
