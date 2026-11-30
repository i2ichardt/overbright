//! Studio's own windows (docs/modding/studio.md, "Windows and shading"): which docks are popped out into their own
//! windows and where those windows stand, and the shading mode of each 3D view. Pure state, no window: the program
//! (`overbright-studio`) opens and moves the windows and reports where they stand; this file keeps what was asked,
//! brings a window whose monitor is gone back onto one that is there ([`fit`]), and reads and writes
//! `studio-windows.toml` beside Studio's other settings.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::workspace::Workspace;

/// The settings file's name (in the folder of `studio-settings.toml`).
pub const FILE: &str = "studio-windows.toml";
/// The file's version; a file of another version is not read.
pub const VERSION: i64 = 1;
/// The smallest pop-out, in physical pixels.
pub const MIN_SIZE: (u32, u32) = (320, 200);
/// How much of a window has to be on a monitor for it to count as there: its title bar can be reached.
pub const VISIBLE_MIN: (i64, i64) = (120, 48);

/// A dock that can be popped out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Dock {
    /// The Runs workspace's list.
    Runs,
    /// The Log tab of the bottom dock.
    Log,
    /// The Browser tab of the right dock.
    Browser,
    /// The 3D view.
    View,
}

impl Dock {
    pub const ALL: [Dock; 4] = [Dock::Runs, Dock::Log, Dock::Browser, Dock::View];

    /// The name in the file and in `ob://` style talk.
    pub fn key(self) -> &'static str {
        match self {
            Dock::Runs => "runs",
            Dock::Log => "log",
            Dock::Browser => "browser",
            Dock::View => "view",
        }
    }

    pub fn from_key(k: &str) -> Option<Dock> {
        Dock::ALL.into_iter().find(|d| d.key() == k)
    }

    /// The word the dock goes by (its tab's, or the view's).
    pub fn name(self) -> &'static str {
        match self {
            Dock::Runs => super::words::t(super::words::RUNS),
            Dock::Log => super::words::t(super::words::LOG),
            Dock::Browser => super::words::t(super::words::BROWSER),
            Dock::View => super::words::t(super::words::VIEW_3D),
        }
    }

    /// The window's id for the toolkit (one per dock).
    pub fn viewport_id(self) -> egui::ViewportId {
        egui::ViewportId::from_hash_of(("studio-popout", self.key()))
    }
}

/// A monitor as the system lists it: its name and its place on the desktop, in physical pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Monitor {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Monitor {
    fn right(&self) -> i64 {
        i64::from(self.x) + i64::from(self.w)
    }

    fn bottom(&self) -> i64 {
        i64::from(self.y) + i64::from(self.h)
    }
}

/// Where a pop-out stands: its outer position and its inner size in physical pixels, and the name of the monitor it
/// was on (an empty name: not known).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub monitor: String,
}

impl Placement {
    /// How many pixels of the window lie on `m`: (width, height) of the overlap.
    fn overlap(&self, m: &Monitor) -> (i64, i64) {
        let (x0, y0) = (i64::from(self.x), i64::from(self.y));
        let (x1, y1) = (x0 + i64::from(self.w), y0 + i64::from(self.h));
        let w = x1.min(m.right()) - x0.max(i64::from(m.x));
        let h = y1.min(m.bottom()) - y0.max(i64::from(m.y));
        (w.max(0), h.max(0))
    }

    fn area_on(&self, m: &Monitor) -> i64 {
        let (w, h) = self.overlap(m);
        w * h
    }

    fn reachable_on(&self, m: &Monitor) -> bool {
        let (w, h) = self.overlap(m);
        w >= VISIBLE_MIN.0.min(i64::from(self.w)) && h >= VISIBLE_MIN.1.min(i64::from(self.h))
    }
}

/// The placement to use now for a saved one on the monitors that are there: unchanged while the window can still be
/// reached on a monitor; else on the monitor it had (when that is still listed) or the first one (the primary), made
/// no larger than the monitor and put inside it. With no monitor listed (the system cannot say) it is unchanged.
pub fn fit(saved: &Placement, monitors: &[Monitor]) -> Placement {
    let Some(first) = monitors.first() else { return saved.clone() };
    if let Some(m) = monitors.iter().find(|m| saved.reachable_on(m)) {
        // On a monitor that is there; the name follows the monitor it is mostly on.
        let best = monitors.iter().max_by_key(|m| saved.area_on(m)).unwrap_or(m);
        return Placement { monitor: best.name.clone(), ..saved.clone() };
    }
    let target = monitors.iter().find(|m| !saved.monitor.is_empty() && m.name == saved.monitor).unwrap_or(first);
    let w = saved.w.clamp(MIN_SIZE.0.min(target.w), target.w.max(1));
    let h = saved.h.clamp(MIN_SIZE.1.min(target.h), target.h.max(1));
    // Centred on the monitor: where it stood is not there any more.
    let x = i64::from(target.x) + (i64::from(target.w) - i64::from(w)) / 2;
    let y = i64::from(target.y) + (i64::from(target.h) - i64::from(h)) / 2;
    Placement { x: x as i32, y: y as i32, w, h, monitor: target.name.clone() }
}

/// A shading mode of a 3D view (View ▸ Shading): the game's own draw, or one that only Studio draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Shade {
    /// What the game draws, exactly (the default).
    #[default]
    Game,
    /// The textures alone, no lighting, fog or lamps.
    Textured,
    /// Flat grey surfaces, no textures and no lighting.
    Unlit,
    /// The vertex lighting alone, no textures.
    Vertex,
    /// The triangles' edges.
    Wire,
}

impl Shade {
    pub const ALL: [Shade; 5] = [Shade::Game, Shade::Textured, Shade::Unlit, Shade::Vertex, Shade::Wire];

    pub fn key(self) -> &'static str {
        match self {
            Shade::Game => "game",
            Shade::Textured => "textured",
            Shade::Unlit => "unlit",
            Shade::Vertex => "vertex",
            Shade::Wire => "wire",
        }
    }

    pub fn from_key(k: &str) -> Option<Shade> {
        Shade::ALL.into_iter().find(|s| s.key() == k)
    }

    pub fn name(self) -> &'static str {
        use super::words as w;
        match self {
            Shade::Game => w::t(w::SHADE_GAME),
            Shade::Textured => w::t(w::SHADE_TEXTURED),
            Shade::Unlit => w::t(w::SHADE_UNLIT),
            Shade::Vertex => w::t(w::SHADE_VERTEX),
            Shade::Wire => w::t(w::SHADE_WIRE),
        }
    }

    /// The mode the view's renderer is given (`SceneMode::shade`; 0 is the game's own shaders).
    pub fn code(self) -> u8 {
        match self {
            Shade::Game => 0,
            Shade::Textured => ob_render::render::SHADE_TEXTURED,
            Shade::Unlit => ob_render::render::SHADE_UNLIT,
            Shade::Vertex => ob_render::render::SHADE_VERTEX,
            Shade::Wire => ob_render::render::SHADE_WIRE,
        }
    }

    /// The next mode, round to the game's (the key's step).
    pub fn next(self) -> Shade {
        let i = Shade::ALL.iter().position(|s| *s == self).unwrap_or(0);
        Shade::ALL[(i + 1) % Shade::ALL.len()]
    }
}

/// The workspaces with a 3D view of their own (a shading mode is kept for each).
pub const SHADED_VIEWS: [Workspace; 2] = [Workspace::World, Workspace::Races];

/// What Studio keeps about its windows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Windows {
    /// The docks popped out, in the order they were popped.
    pub open: Vec<Dock>,
    /// Where each pop-out stood last (kept after it docks back, so the next pop-out opens there).
    pub placed: BTreeMap<Dock, Placement>,
    /// The shading mode of each 3D view (absent: the game's).
    pub shading: BTreeMap<Workspace, Shade>,
}

fn shade_key(w: Workspace) -> &'static str {
    match w {
        Workspace::Races => "races",
        _ => "world",
    }
}

impl Windows {
    pub fn is_open(&self, d: Dock) -> bool {
        self.open.contains(&d)
    }

    /// Pop `d` out (already out: nothing).
    pub fn pop_out(&mut self, d: Dock) -> bool {
        if self.is_open(d) {
            return false;
        }
        self.open.push(d);
        true
    }

    /// Dock `d` back (not out: nothing).
    pub fn dock_back(&mut self, d: Dock) -> bool {
        let n = self.open.len();
        self.open.retain(|o| *o != d);
        self.open.len() != n
    }

    /// The shading mode of `w`'s view.
    pub fn shade(&self, w: Workspace) -> Shade {
        self.shading.get(&w).copied().unwrap_or_default()
    }

    pub fn set_shade(&mut self, w: Workspace, s: Shade) {
        if s == Shade::Game {
            self.shading.remove(&w);
        } else {
            self.shading.insert(w, s);
        }
    }

    /// Record where a pop-out stands.
    pub fn place(&mut self, d: Dock, p: Placement) -> bool {
        if self.placed.get(&d) == Some(&p) {
            return false;
        }
        self.placed.insert(d, p);
        true
    }

    /// The file's text.
    pub fn write(&self) -> String {
        let mut s = format!("version = {VERSION}\n");
        if !self.shading.is_empty() {
            s.push_str("\n[shading]\n");
            for w in SHADED_VIEWS {
                if let Some(m) = self.shading.get(&w) {
                    s.push_str(&format!("{} = \"{}\"\n", shade_key(w), m.key()));
                }
            }
        }
        for d in Dock::ALL {
            let p = self.placed.get(&d);
            if p.is_none() && !self.is_open(d) {
                continue;
            }
            s.push_str(&format!("\n[popout.{}]\nopen = {}\n", d.key(), self.is_open(d)));
            if let Some(p) = p {
                s.push_str(&format!("x = {}\ny = {}\nw = {}\nh = {}\nmonitor = {:?}\n", p.x, p.y, p.w, p.h, p.monitor));
            }
        }
        s
    }

    /// Read the file's text; what it does not say (another version, a wrong value) is the default.
    pub fn read(text: &str) -> Windows {
        let mut out = Windows::default();
        let Ok(t) = text.parse::<toml::Table>() else { return out };
        if t.get("version").and_then(toml::Value::as_integer) != Some(VERSION) {
            return out;
        }
        if let Some(sh) = t.get("shading").and_then(toml::Value::as_table) {
            for w in SHADED_VIEWS {
                if let Some(m) = sh.get(shade_key(w)).and_then(toml::Value::as_str).and_then(Shade::from_key) {
                    out.set_shade(w, m);
                }
            }
        }
        if let Some(po) = t.get("popout").and_then(toml::Value::as_table) {
            for d in Dock::ALL {
                let Some(s) = po.get(d.key()).and_then(toml::Value::as_table) else { continue };
                let int = |n: &str| s.get(n).and_then(toml::Value::as_integer);
                if let (Some(x), Some(y), Some(w), Some(h)) = (int("x"), int("y"), int("w"), int("h"))
                    && let (Ok(x), Ok(y), Ok(w), Ok(h)) =
                        (i32::try_from(x), i32::try_from(y), u32::try_from(w), u32::try_from(h))
                    && w >= 1
                    && h >= 1
                {
                    let monitor = s.get("monitor").and_then(toml::Value::as_str).unwrap_or_default().to_string();
                    out.placed.insert(d, Placement { x, y, w, h, monitor });
                }
                if s.get("open").and_then(toml::Value::as_bool) == Some(true) {
                    out.pop_out(d);
                }
            }
        }
        out
    }

    fn path() -> PathBuf {
        ob_core::platform::dirs::config().join(FILE)
    }

    /// Read the saved windows (Studio's start).
    pub fn load() -> Windows {
        std::fs::read_to_string(Self::path()).map(|t| Windows::read(&t)).unwrap_or_default()
    }

    /// Keep the windows.
    pub fn save(&self) {
        let f = Self::path();
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Err(e) = std::fs::write(&f, self.write()) {
            log::warn!("studio: could not save {}: {e}", f.display());
        }
    }
}
