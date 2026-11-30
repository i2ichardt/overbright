//! The settings of NFSU2 Extra Options, the common community add-on of the original game
//! (`NFSU2ExtraOptionsSettings.ini`, an INI file with `//` comments; docs/playing/extra-options.md). The launcher
//! brings them over: each setting that has a counterpart among Overbright's own settings becomes that setting, and
//! every other one is listed with the reason it is not brought over. Nothing here changes a file: [`plan`] says
//! what would change, the launcher applies it through its own settings.

use std::path::{Path, PathBuf};

/// The add-on's settings file.
pub const FILE: &str = "NFSU2ExtraOptionsSettings.ini";

/// Where the add-on keeps its file in a game folder: next to its script in `scripts/` (the ASI loader's folder),
/// or in the game folder itself.
pub fn find(game: &Path) -> Option<PathBuf> {
    [game.join("scripts").join(FILE), game.join(FILE)].into_iter().find(|p| p.is_file())
}

/// One `key = value` line of the file.
#[derive(Clone, Debug, PartialEq)]
pub struct Setting {
    pub section: String,
    pub key: String,
    pub value: String,
}

/// A change of Overbright's settings that a setting of the file asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    /// The display: full screen (true) or a window.
    Fullscreen(bool),
    /// Skip Intro Movies (`enh.skip_movies`).
    SkipMovies(bool),
}

/// What becomes of one setting.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// Brought over as these changes.
    Set(Vec<Change>),
    /// The value is the original game's: nothing to change.
    AsOriginal,
    /// Overbright has no counterpart (the reason): the original's behaviour stays.
    NoCounterpart(&'static str),
    /// A section or key the add-on's file does not have.
    Unknown,
}

/// Reads the file's text: `[Section]` lines and `key = value` lines, `//` and `;` starting a comment.
pub fn parse(text: &str) -> Vec<Setting> {
    let mut section = String::new();
    let mut out = Vec::new();
    for raw in text.lines() {
        let line = raw.split("//").next().unwrap_or("");
        let line = line.split(';').next().unwrap_or("").trim();
        if let Some(s) = line.strip_prefix('[').and_then(|l| l.split(']').next()) {
            section = s.trim().to_string();
        } else if let Some((k, v)) = line.split_once('=') {
            out.push(Setting { section: section.clone(), key: k.trim().to_string(), value: v.trim().to_string() });
        }
    }
    out
}

fn on(v: &str) -> bool {
    v.trim().parse::<f64>().is_ok_and(|n| n != 0.0)
}

/// The reasons a setting is not brought over.
const HOTKEY: &str = "a key for one of the add-on's own switches; Overbright has no such switch";
const PATCH: &str = "a change of the original game's code with no Overbright setting; Overbright plays as the original";
const ONLINE: &str = "online and LAN play are not part of Overbright";
const AUDIO: &str = "the game's Audio page sets each volume, down to silent; the launcher leaves audio alone";
const OWN: &str = "Overbright does this already in its own way (the launcher's display settings)";

/// What becomes of `s` (the add-on's sections and keys as its own file lists them).
pub fn outcome(s: &Setting) -> Outcome {
    let v = s.value.as_str();
    match (s.section.as_str(), s.key.as_str()) {
        ("Misc", "WindowedMode") => match v.trim() {
            "0" => Outcome::AsOriginal,
            _ => Outcome::Set(vec![Change::Fullscreen(false)]),
        },
        ("Misc", "SkipMovies") if on(v) => Outcome::Set(vec![Change::SkipMovies(true)]),
        ("Misc", "SkipMovies") => Outcome::AsOriginal,
        ("Misc", "EnableSound" | "EnableMusic") if !on(v) => Outcome::NoCounterpart(AUDIO),
        ("Misc", "EnableSound" | "EnableMusic") => Outcome::AsOriginal,
        ("Misc", "AllowMultipleInstances") => Outcome::NoCounterpart(OWN),
        ("Hotkeys", "AnyTrackInAnyMode" | "Headlights" | "FreezeCamera" | "UnlockAllThings" | "AutoDrive")
        | ("Hotkeys", "EnableSaveLoadHotPos") => Outcome::NoCounterpart(HOTKEY),
        ("OpponentControllers", "MaximumLANPlayers") | ("Menu", "ShowOnline") => Outcome::NoCounterpart(ONLINE),
        (
            "LapControllers" | "OpponentControllers" | "Drift" | "Menu" | "Gameplay" | "Weather" | "Fixes" | "Misc",
            _,
        ) if known(&s.section, &s.key) => Outcome::NoCounterpart(PATCH),
        _ => Outcome::Unknown,
    }
}

/// The keys of the add-on's file, by section (its settings file and the code that reads it).
const KEYS: &[(&str, &[&str])] = &[
    (
        "Hotkeys",
        &["AnyTrackInAnyMode", "Headlights", "FreezeCamera", "UnlockAllThings", "AutoDrive", "EnableSaveLoadHotPos"],
    ),
    ("LapControllers", &["Minimum", "Maximum", "KOEnabled"]),
    ("OpponentControllers", &["Minimum", "Maximum", "KOEnabled", "MaximumLANPlayers"]),
    ("Drift", &["MaximumMultiplier", "PlusSign", "ShowWithoutMultiplying", "HideNiftyDriftMessages"]),
    (
        "Menu",
        &[
            "ShowOutrun",
            "ShowMoreRaceOptions",
            "ShowOnline",
            "ShowSubs",
            "ShowSpecialVinyls",
            "ShowDebugCarCustomize",
            "ShowDebugEventID",
            "AnyTrackInAnyRaceMode",
            "FreeRunTrackSelect",
            "OutrunTrackSelect",
            "SplashScreenTimeLimit",
            "ShowcaseCamInfiniteYRotation",
            "AllowLongerProfileNames",
            "DisableTakeover",
            "ShowLanguageSelectScreen",
        ],
    ),
    (
        "Gameplay",
        &[
            "EnableHiddenCameraModes",
            "EnableDebugCamera",
            "GameSpeed",
            "WorldAnimationSpeed",
            "HeadlightsMode",
            "LowBeamBrightness",
            "HighBeamBrightness",
            "RemoveRaceBarriers",
            "RemoveLockedAreaBarriers",
            "ShowPercentOn1LapRaces",
            "GameRegion",
            "StartingCash",
            "UnlockRegionalCars",
            "UnlockAllThings",
            "NeonBrightness",
            "NosTrailRepeatCount",
        ],
    ),
    (
        "Weather",
        &[
            "AlwaysRain",
            "GeneralRainAmount",
            "RoadReflectionAmount",
            "RainSize",
            "RainIntensity",
            "RainCrossing",
            "RainSpeed",
            "RainGravity",
        ],
    ),
    ("Fixes", &["DisappearingWheelsFix", "ExperimentalSplitScreenFix", "DamageFix", "MegalowPartsFix"]),
    ("Misc", &["WindowedMode", "SkipMovies", "EnableSound", "EnableMusic", "AllowMultipleInstances"]),
];

fn known(section: &str, key: &str) -> bool {
    KEYS.iter().any(|(s, keys)| *s == section && keys.contains(&key))
}

/// Every setting of the file with what becomes of it, in file order.
pub fn plan(text: &str) -> Vec<(Setting, Outcome)> {
    parse(text)
        .into_iter()
        .map(|s| {
            let o = outcome(&s);
            (s, o)
        })
        .collect()
}

/// The changes of a plan, in file order.
pub fn changes(plan: &[(Setting, Outcome)]) -> Vec<Change> {
    plan.iter().flat_map(|(_, o)| if let Outcome::Set(c) = o { c.clone() } else { Vec::new() }).collect()
}

/// One line per setting for the launcher's result list: "Misc / SkipMovies = 1: Skip Intro Movies on".
pub fn line(s: &Setting, o: &Outcome) -> String {
    let what = match o {
        Outcome::Set(c) => c.iter().map(change_words).collect::<Vec<_>>().join(", "),
        Outcome::AsOriginal => "as in the original, nothing to change".into(),
        Outcome::NoCounterpart(why) => format!("not brought over: {why}"),
        Outcome::Unknown => "not a setting of Extra Options".into(),
    };
    format!("{} / {} = {}: {what}", s.section, s.key, s.value)
}

/// A change in the words of the launcher's pages.
pub fn change_words(c: &Change) -> String {
    match c {
        Change::Fullscreen(true) => "Display: full screen".into(),
        Change::Fullscreen(false) => "Display: window".into(),
        Change::SkipMovies(on) => format!("Skip Intro Movies {}", if *on { "on" } else { "off" }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The add-on's own shipped file, as its project publishes it (keys, values and comments as written there).
    const SHIPPED: &str = "[Hotkeys] // key values (decimal)\nAnyTrackInAnyMode = 36 // Home\nEnableSaveLoadHotPos = 0\n\n\
        [LapControllers]\nMinimum = 0\nMaximum = 127\n\n[Menu]\nShowOnline = 1\nSplashScreenTimeLimit = 30\n\n\
        [Gameplay]\nStartingCash = 0\nGameSpeed = 1\n\n[Fixes]\nDamageFix = 1\n\n\
        [Misc]\nWindowedMode = 0 // 0 = False (Default), 1 = True, 2 = Bordered\nSkipMovies = 0\nEnableSound = 1\nEnableMusic = 1\nAllowMultipleInstances = 0\n";

    #[test]
    fn the_shipped_file_changes_nothing() {
        let p = plan(SHIPPED);
        assert_eq!(p.len(), 14);
        assert!(changes(&p).is_empty());
        assert!(p.iter().all(|(_, o)| !matches!(o, Outcome::Unknown)), "{p:?}");
        assert_eq!(p[0].0, Setting { section: "Hotkeys".into(), key: "AnyTrackInAnyMode".into(), value: "36".into() });
    }

    #[test]
    fn the_settings_with_a_counterpart_come_over() {
        let text = SHIPPED
            .replace("WindowedMode = 0", "WindowedMode = 2")
            .replace("SkipMovies = 0", "SkipMovies = 1")
            .replace("EnableMusic = 1", "EnableMusic = 0");
        let p = plan(&text);
        assert_eq!(changes(&p), [Change::Fullscreen(false), Change::SkipMovies(true)]);
        let lines: Vec<String> = p.iter().map(|(s, o)| line(s, o)).collect();
        assert!(lines.contains(&"Misc / SkipMovies = 1: Skip Intro Movies on".to_string()), "{lines:?}");
        assert!(lines.iter().any(|l| l.starts_with("Gameplay / StartingCash = 0: not brought over")), "{lines:?}");
        assert!(lines.iter().any(|l| l.starts_with("Misc / EnableMusic = 0: not brought over")), "{lines:?}");
    }

    #[test]
    fn an_unknown_key_is_said_so_and_the_file_is_found_in_scripts() {
        assert_eq!(
            outcome(&Setting { section: "Misc".into(), key: "Turbo".into(), value: "1".into() }),
            Outcome::Unknown
        );
        let s = ob_testkit::Scratch::new("exopts-find");
        assert_eq!(find(s.path()), None);
        std::fs::create_dir_all(s.path().join("scripts")).unwrap();
        std::fs::write(s.path().join("scripts").join(FILE), SHIPPED).unwrap();
        assert_eq!(find(s.path()), Some(s.path().join("scripts").join(FILE)));
    }
}
