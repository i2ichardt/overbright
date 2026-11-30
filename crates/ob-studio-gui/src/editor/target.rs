//! The test target that stays: F5 tests what was last chosen to test (a race with Test race, a spot with Drive here,
//! with the car and clock Test car and clock… names) until something else is chosen, from any workspace. It is kept
//! per mod in `.editor/editor.toml` with the mod's other view state (never in the mod itself, never shared), and the
//! status bar names it.
//!
//! ```toml
//! [test]
//! race = "docks-sprint"     # or: at = [x, y, z, heading]
//! car = "240SX"
//! clock = 600.0
//! ```

use glam::Vec3;

use super::state::EditorState;
use super::testplay::Target;
use crate::studio::words;
use ob_map::tools::map::link;
use ob_map::tools::map::link::Focus;

/// The `[test]` table of an `editor.toml` that was read: the target and the car and clock. Anything that does not
/// read, or that the game would not take, is dropped (the file is never trusted).
pub fn read(t: &toml::Table) -> (Option<Target>, Focus) {
    let Some(test) = t.get("test").and_then(|v| v.as_table()) else { return (None, Focus::default()) };
    let num = |v: &toml::Value| v.as_float().or_else(|| v.as_integer().map(|i| i as f64)).map(|v| v as f32);
    let target = match (test.get("race").and_then(|v| v.as_str()), test.get("at").and_then(|v| v.as_array())) {
        (Some(id), _) if !id.is_empty() && id.len() <= 64 => Some(Target::Race(id.to_string())),
        (_, Some(a)) => {
            let n: Vec<f32> = a.iter().filter_map(num).collect();
            (n.len() == 4 && n.iter().all(|v| v.is_finite())).then(|| Target::At(Vec3::new(n[0], n[1], n[2]), n[3]))
        }
        _ => None,
    };
    let focus = Focus {
        car: test.get("car").and_then(|v| v.as_str()).map(str::to_string),
        clock: test.get("clock").and_then(num),
    };
    (target, if focus.valid() { focus } else { Focus::default() })
}

/// The `[test]` table as `editor.toml` text (empty when there is nothing to keep).
pub fn write(target: Option<&Target>, focus: &Focus) -> String {
    let mut s = String::new();
    match target {
        Some(Target::Race(id)) => s.push_str(&format!("race = {id:?}\n")),
        Some(Target::At(p, h)) => s.push_str(&format!("at = [{:?}, {:?}, {:?}, {:?}]\n", p.x, p.y, p.z, h)),
        None => {}
    }
    if let Some(c) = focus.car.as_deref().filter(|c| link::valid_car(c)) {
        s.push_str(&format!("car = {c:?}\n"));
    }
    if let Some(c) = focus.clock.filter(|c| c.is_finite()) {
        s.push_str(&format!("clock = {c:?}\n"));
    }
    if s.is_empty() { s } else { format!("\n[test]\n{s}") }
}

/// What is kept as the target now: `target` chosen (None: the one there is stays). Marks the view state to be
/// written when it changed.
pub fn choose(s: &mut EditorState, target: Target) {
    if s.test_target.as_ref() != Some(&target) {
        s.test_target = Some(target);
        s.target_dirty = true;
    }
}

/// The target as the status bar names it: `F5: Test race 'Docks sprint'`, `F5: Drive here (120, -40)`, then the car
/// and clock when they are set. `race_name` finds a race's name by its id (None: the mod has no such race, the id is
/// said). `short` leaves the car and clock out.
pub fn words(target: &Target, focus: &Focus, race_name: impl Fn(&str) -> Option<String>, short: bool) -> String {
    let mut w = match target {
        Target::Race(id) => words::f5_race(&race_name(id).filter(|n| !n.is_empty()).unwrap_or_else(|| id.clone())),
        Target::At(p, _) => words::f5_here(p.x, p.y),
    };
    if !short {
        if let Some(c) = &focus.car {
            w.push_str(&words::f5_car(c));
        }
        if let Some(c) = focus.clock {
            w.push_str(&words::f5_clock(c));
        }
    }
    w
}

/// [`words`] for the open editor's state.
pub fn state_words(s: &EditorState, short: bool) -> Option<String> {
    let t = s.test_target.as_ref()?;
    Some(words(t, &s.run_focus, |id| s.session.map.races.iter().find(|r| r.id == id).map(|r| r.name.clone()), short))
}
