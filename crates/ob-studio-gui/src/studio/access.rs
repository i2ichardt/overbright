//! The window's accessibility settings (Settings page; docs/modding/studio.md, "Accessibility"): UI size, high
//! contrast and reduced motion. They are Studio's own and kept in `studio-settings.toml` beside the world view's
//! choice, for every mod; the game never reads them.
//!
//! The values are process-wide (the colour tokens are read from everywhere the window draws); the page changes
//! them through [`set_ui_size`], [`set_high_contrast`] and [`set_reduced_motion`] and then [`save`]s.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use ob_look::lamp::Mark;

use crate::editor::theme;

use super::layout;
use super::words;

/// The UI size the player chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum UiSize {
    /// By the window's height (`layout::ui_scale`).
    #[default]
    Auto,
    P100,
    P125,
    P150,
    P200,
}

impl UiSize {
    pub const ALL: [UiSize; 5] = [UiSize::Auto, UiSize::P100, UiSize::P125, UiSize::P150, UiSize::P200];

    /// The fixed factor, or None for Auto.
    pub fn factor(self) -> Option<f32> {
        match self {
            UiSize::Auto => None,
            UiSize::P100 => Some(1.0),
            UiSize::P125 => Some(1.25),
            UiSize::P150 => Some(1.5),
            UiSize::P200 => Some(2.0),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            UiSize::Auto => words::t(words::UI_SIZE_AUTO),
            UiSize::P100 => "100%",
            UiSize::P125 => "125%",
            UiSize::P150 => "150%",
            UiSize::P200 => "200%",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            UiSize::Auto => "auto",
            UiSize::P100 => "100",
            UiSize::P125 => "125",
            UiSize::P150 => "150",
            UiSize::P200 => "200",
        }
    }

    pub fn parse(v: &str) -> Option<UiSize> {
        UiSize::ALL.into_iter().find(|s| s.key() == v.trim().to_ascii_lowercase())
    }
}

/// What the player chose for the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Access {
    pub ui_size: UiSize,
    pub high_contrast: bool,
    pub reduced_motion: bool,
    /// The performance overlay ([`super::perf`]): off until chosen.
    pub perf_overlay: bool,
}

static UI_SIZE: AtomicU8 = AtomicU8::new(0);
static REDUCED_MOTION: AtomicBool = AtomicBool::new(false);
static PERF_OVERLAY: AtomicBool = AtomicBool::new(false);

/// The choices in force.
pub fn current() -> Access {
    Access {
        ui_size: UiSize::ALL[UI_SIZE.load(Ordering::Relaxed) as usize % UiSize::ALL.len()],
        high_contrast: theme::high_contrast(),
        reduced_motion: REDUCED_MOTION.load(Ordering::Relaxed),
        perf_overlay: PERF_OVERLAY.load(Ordering::Relaxed),
    }
}

pub fn set(a: Access) {
    set_ui_size(a.ui_size);
    set_high_contrast(a.high_contrast);
    set_reduced_motion(a.reduced_motion);
    set_perf_overlay(a.perf_overlay);
}

pub fn set_ui_size(s: UiSize) {
    UI_SIZE.store(UiSize::ALL.iter().position(|x| *x == s).unwrap_or(0) as u8, Ordering::Relaxed);
}

pub fn set_high_contrast(on: bool) {
    theme::set_high_contrast(on);
}

pub fn set_reduced_motion(on: bool) {
    REDUCED_MOTION.store(on, Ordering::Relaxed);
}

pub fn set_perf_overlay(on: bool) {
    PERF_OVERLAY.store(on, Ordering::Relaxed);
}

pub fn perf_overlay() -> bool {
    PERF_OVERLAY.load(Ordering::Relaxed)
}

pub fn reduced_motion() -> bool {
    REDUCED_MOTION.load(Ordering::Relaxed)
}

/// The UI scale for a window of `w` × `h` points at the system's scale 1 with the choice in force: the chosen
/// factor in place of the height's rule, kept under the same limit (the window never falls under its smallest
/// size) and never under 1.
pub fn ui_scale(w: u32, h: u32) -> f32 {
    layout::ui_scale_with(w, h, current().ui_size.factor())
}

/// The window's own settings, as lines of the settings file.
pub fn to_text(a: &Access) -> String {
    format!(
        "ui_size = \"{}\"\nhigh_contrast = {}\nreduced_motion = {}\nperf_overlay = {}\n",
        a.ui_size.key(),
        a.high_contrast,
        a.reduced_motion,
        a.perf_overlay
    )
}

/// The choices in a settings file's text (what it does not say stays at the default).
pub fn from_text(text: &str) -> Access {
    let Ok(t) = text.parse::<toml::Table>() else { return Access::default() };
    Access {
        ui_size: t.get("ui_size").and_then(toml::Value::as_str).and_then(UiSize::parse).unwrap_or_default(),
        high_contrast: t.get("high_contrast").and_then(toml::Value::as_bool).unwrap_or(false),
        reduced_motion: t.get("reduced_motion").and_then(toml::Value::as_bool).unwrap_or(false),
        perf_overlay: t.get("perf_overlay").and_then(toml::Value::as_bool).unwrap_or(false),
    }
}

/// Read the saved choices (Studio's start).
pub fn load() {
    if let Ok(t) = std::fs::read_to_string(crate::editor::weak::path()) {
        set(from_text(&t));
    }
}

/// Keep every setting of the window (the world view's choice and these).
pub fn save() {
    crate::editor::weak::save(crate::editor::weak::pref());
}

/// Apply the choices to a window's context: the look's tokens and the animations.
pub fn apply(ctx: &egui::Context) {
    theme::apply(ctx);
    if reduced_motion() {
        ctx.all_styles_mut(|s| s.animation_time = 0.0);
    }
}

/// How a status mark is told apart without its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MarkShape {
    /// A filled disc with a tick.
    Tick,
    /// A ring with a dot.
    Ring,
    /// A triangle with an exclamation mark.
    Triangle,
    /// A rounded square with a cross.
    Square,
    /// An open arc that turns.
    Arc,
}

/// The shape a mark is drawn in (`draw::lamp`).
pub fn shape(m: Mark) -> MarkShape {
    match m {
        Mark::Ok => MarkShape::Tick,
        Mark::Info => MarkShape::Ring,
        Mark::Warn => MarkShape::Triangle,
        Mark::Error => MarkShape::Square,
        Mark::Busy => MarkShape::Arc,
    }
}

/// The mark's name in words (tooltips, the screen reader's labels).
pub fn mark_word(m: Mark) -> &'static str {
    match m {
        Mark::Ok => words::t(words::MARK_OK),
        Mark::Info => words::t(words::MARK_INFO),
        Mark::Warn => words::t(words::MARK_WARN),
        Mark::Error => words::t(words::MARK_ERROR),
        Mark::Busy => words::t(words::MARK_BUSY),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settings_round_trip_through_the_file() {
        for ui_size in UiSize::ALL {
            for (high_contrast, reduced_motion, perf_overlay) in
                [(false, false, false), (true, false, true), (false, true, false), (true, true, true)]
            {
                let a = Access { ui_size, high_contrast, reduced_motion, perf_overlay };
                assert_eq!(from_text(&to_text(&a)), a);
            }
        }
    }

    #[test]
    fn the_file_keeps_the_world_view_beside_them() {
        let text = format!(
            "{}{}",
            crate::editor::weak::to_text(crate::editor::weak::Pref::Weak),
            to_text(&Access { ui_size: UiSize::P150, high_contrast: true, reduced_motion: true, perf_overlay: true })
        );
        assert_eq!(crate::editor::weak::from_text(&text), crate::editor::weak::Pref::Weak);
        assert_eq!(from_text(&text).ui_size, UiSize::P150);
        // A file from before these settings, a broken one and a wrong value: the defaults.
        assert_eq!(from_text("world_view = \"full\"\n"), Access::default());
        assert_eq!(from_text("ui_size = [[["), Access::default());
        assert_eq!(from_text("ui_size = \"300\"\nhigh_contrast = 3\n"), Access::default());
    }

    #[test]
    fn a_fixed_size_keeps_the_smallest_window_and_never_goes_under_one() {
        assert_eq!(layout::ui_scale_with(1920, 1080, None), layout::ui_scale(1920, 1080));
        assert_eq!(layout::ui_scale_with(1920, 1080, Some(1.0)), 1.0);
        assert_eq!(layout::ui_scale_with(3840, 2160, Some(1.5)), 1.5);
        // 1280 × 720 has room for 960 × 600 only at 1.2: a larger choice is held back.
        assert!(layout::ui_scale_with(1280, 720, Some(2.0)) <= 1280.0 / layout::WINDOW_MIN.0);
        assert!(layout::ui_scale_with(900, 500, Some(1.0)) >= 1.0);
    }

    /// Every status is told by a shape of its own and by words, never by colour alone.
    #[test]
    fn no_status_is_shown_by_colour_alone() {
        let all = [Mark::Ok, Mark::Info, Mark::Warn, Mark::Error, Mark::Busy];
        let mut shapes: Vec<MarkShape> = all.iter().map(|m| shape(*m)).collect();
        shapes.sort_by_key(|s| format!("{s:?}"));
        shapes.dedup();
        assert_eq!(shapes.len(), all.len(), "each mark has its own shape");
        let mut names: Vec<&str> = all.iter().map(|m| mark_word(*m)).collect();
        assert!(names.iter().all(|n| !n.is_empty()));
        names.sort();
        names.dedup();
        assert_eq!(names.len(), all.len(), "each mark has its own word");
    }
}
