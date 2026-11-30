//! The Changes preview: what a changed item looks like against the original, drawn in World and Races. A moved
//! prop shows the original as a ghost where it stood, a hidden one where it stood, an added one where it now is;
//! a race shows its route as the original's against yours. Where another enabled mod's value wins in your game,
//! that layer's version is drawn too. The ghost is the editor's own box outline (the selection's) and its route
//! line; the colours are the three source marks' (a dim ring for the original, lime for yours, the pink diamond's
//! for another mod).
//!
//! [`of_row`] makes the preview of one Changes row (a plain description, tested without a window); the shell
//! publishes it for the editor ([`publish`], as the Stack chip's counts are) and [`GhostOverlay`] draws it.

use std::sync::Arc;

use egui::{Color32, Context, Painter, Rect};
use glam::{Mat3, Vec2, Vec3};
use ob_studio::changes::{From, Row, Value, map};

use crate::editor::app::Overlay;
use crate::editor::state::EditorState;
use crate::editor::theme::{rgb, tokens};

use super::words;

/// Whose version a ghost is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Original,
    Yours,
    /// Another enabled mod's, which wins in your game.
    Other,
}

/// What the mod did to a prop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Moved,
    Added,
    Hidden,
}

/// One version of a prop: where it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Stand {
    pub role: Role,
    pub at: Vec3,
}

/// One version of a route: its points (x, y).
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    pub role: Role,
    pub points: Vec<Vec2>,
}

/// What a focused Changes row shows in the 3D view.
#[derive(Clone, Debug, PartialEq)]
pub enum Preview {
    Prop {
        /// The item's key (`placement` kind) and the solid it is made of.
        key: String,
        solid: String,
        change: Change,
        /// The heading of the prop in degrees (None: the placement's own).
        heading: Option<f32>,
        stands: Vec<Stand>,
        /// The other mod's pack folder when its version is drawn.
        other: Option<String>,
    },
    Route {
        key: String,
        name: String,
        routes: Vec<Route>,
        other: Option<String>,
    },
}

impl Preview {
    pub fn key(&self) -> &str {
        match self {
            Preview::Prop { key, .. } | Preview::Route { key, .. } => key,
        }
    }

    /// The roles drawn, in drawing order.
    pub fn roles(&self) -> Vec<Role> {
        match self {
            Preview::Prop { stands, .. } => stands.iter().map(|s| s.role).collect(),
            Preview::Route { routes, .. } => routes.iter().map(|r| r.role).collect(),
        }
    }
}

fn vec3(v: &toml::Value) -> Option<Vec3> {
    let a = v.as_array()?;
    let f = |i: usize| a.get(i).and_then(|x| x.as_float().or(x.as_integer().map(|n| n as f64)));
    Some(Vec3::new(f(0)? as f32, f(1)? as f32, f(2)? as f32))
}

fn points(v: &toml::Value) -> Vec<Vec2> {
    v.as_array().map(|a| a.iter().filter_map(|p| vec3_2(p)).collect()).unwrap_or_default()
}

fn vec3_2(v: &toml::Value) -> Option<Vec2> {
    let a = v.as_array()?;
    let f = |i: usize| a.get(i).and_then(|x| x.as_float().or(x.as_integer().map(|n| n as f64)));
    Some(Vec2::new(f(0)? as f32, f(1)? as f32))
}

/// The original place an original placement's key names (`<region>/<section>/<solid>/<x>:<y>:<z>/<nth>`).
pub fn key_place(key: &str) -> Option<(String, Vec3)> {
    let parts: Vec<&str> = key.split('/').collect();
    let at = parts.get(3)?;
    let c: Vec<f32> = at.split(':').filter_map(|n| n.parse().ok()).collect();
    let solid = parts.get(2)?.to_string();
    (c.len() == 3).then(|| (solid, Vec3::new(c[0], c[1], c[2])))
}

/// The placement the key names as the map format has it (None: not an original placement's key).
pub fn prop_ref(key: &str) -> Option<ob_map::tools::map::format::PropRef> {
    let parts: Vec<&str> = key.split('/').collect();
    let (solid, at) = key_place(key)?;
    Some(ob_map::tools::map::format::PropRef {
        region: parts.first()?.to_string(),
        section: parts.get(1)?.parse().ok()?,
        solid,
        at,
        nth: parts.get(4)?.parse().ok()?,
    })
}

fn value<'a>(r: &'a Row, field: &str) -> Option<&'a Value> {
    r.values.iter().find(|v| v.field == field)
}

/// The preview of a Changes row: None for a texture (it has its own thumbnails), for a row the mod only restates
/// (nothing differs from the original) and for an item with nothing to place.
pub fn of_row(r: &Row) -> Option<Preview> {
    if !r.edited() && !r.loses() {
        return None;
    }
    match r.kind {
        map::PLACEMENT => prop_of(r),
        map::RACE => route_of(r),
        _ => None,
    }
}

fn prop_of(r: &Row) -> Option<Preview> {
    let hidden = value(r, "disabled").is_some_and(|v| v.yours.is_some());
    let pos = value(r, "position");
    let solid_of = || value(r, "solid").and_then(|v| v.yours.clone().or(v.game.clone())).and_then(|v| v.as_str().map(str::to_string));
    let heading = value(r, "heading")
        .and_then(|v| v.yours.as_ref().or(v.game.as_ref()))
        .and_then(|v| v.as_float().or(v.as_integer().map(|n| n as f64)))
        .map(|h| h as f32);
    let mut stands = vec![];
    let (solid, change) = if r.added {
        let p = pos.and_then(|v| v.yours.as_ref().or(v.game.as_ref())).and_then(vec3)?;
        stands.push(Stand { role: Role::Yours, at: p });
        (solid_of()?, Change::Added)
    } else {
        let (solid, at) = key_place(&r.key)?;
        stands.push(Stand { role: Role::Original, at });
        if hidden {
            (solid, Change::Hidden)
        } else {
            let p = pos.and_then(|v| v.yours.as_ref()).and_then(vec3)?;
            stands.push(Stand { role: Role::Yours, at: p });
            (solid, Change::Moved)
        }
    };
    let mut other = None;
    if let Some(v) = pos.filter(|v| v.loses())
        && let (From::Other(who), Some(g)) = (&v.from, v.game.as_ref().and_then(vec3))
    {
        stands.push(Stand { role: Role::Other, at: g });
        other = Some(who.clone());
    }
    Some(Preview::Prop { key: r.key.clone(), solid, change, heading, stands, other })
}

fn route_of(r: &Row) -> Option<Preview> {
    let v = value(r, "checkpoints")?;
    let mut routes = vec![];
    if let Some(o) = v.original.as_ref() {
        routes.push(Route { role: Role::Original, points: points(o) });
    }
    if let Some(y) = v.yours.as_ref() {
        routes.push(Route { role: Role::Yours, points: points(y) });
    }
    let mut other = None;
    if v.loses()
        && let (From::Other(who), Some(g)) = (&v.from, v.game.as_ref())
    {
        routes.push(Route { role: Role::Other, points: points(g) });
        other = Some(who.clone());
    }
    routes.retain(|r| r.points.len() >= 2);
    if routes.is_empty() {
        return None;
    }
    let name = value(r, "name")
        .and_then(|v| v.yours.clone().or(v.game.clone()))
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_else(|| r.key.clone());
    Some(Preview::Route { key: r.key.clone(), name, routes, other })
}

// ---- published for the editor ----------------------------------------------------------------------------------

fn id() -> egui::Id {
    egui::Id::new(("studio", "changes-preview"))
}

/// Make `p` (or nothing) the preview the editor's view draws on this context.
pub fn publish(ctx: &Context, p: Option<Arc<Preview>>) {
    ctx.data_mut(|d| d.insert_temp(id(), p));
}

/// The preview published for the view (None: none shown).
pub fn published(ctx: &Context) -> Option<Arc<Preview>> {
    ctx.data(|d| d.get_temp::<Option<Arc<Preview>>>(id())).flatten()
}

/// The colour of a version: the source marks'.
pub fn colour(role: Role) -> Color32 {
    let t = tokens();
    match role {
        Role::Original => rgb(t.dim),
        Role::Yours => rgb(t.lime),
        Role::Other => rgb(t.streak),
    }
}

/// The word under a version in the legend and on its label.
pub fn role_word(role: Role) -> &'static str {
    match role {
        Role::Original => words::t(words::ORIGINAL),
        Role::Yours => words::t(words::YOURS),
        Role::Other => words::t(words::IN_YOUR_GAME),
    }
}

/// The strip's line over the view: what is drawn and in which colours.
pub fn strip_words(p: &Preview) -> String {
    let what = match p {
        Preview::Prop { change: Change::Added, .. } => words::t(words::PREVIEW_ADDED),
        Preview::Prop { change: Change::Hidden, .. } => words::t(words::PREVIEW_HIDDEN),
        Preview::Prop { .. } => words::t(words::PREVIEW_MOVED),
        Preview::Route { routes, .. } if routes.iter().any(|r| r.role == Role::Original) => {
            words::t(words::PREVIEW_ROUTE)
        }
        Preview::Route { .. } => words::t(words::PREVIEW_ROUTE_ADDED),
    };
    let mut roles = p.roles();
    roles.dedup();
    let legend: Vec<String> = roles.iter().map(|r| role_word(*r).to_lowercase()).collect();
    format!("{what} · {}", legend.join(" · "))
}

/// A rotation from a heading in degrees (the heading's own inverse: the matrix's rows are the local axes).
pub fn rotation_of(heading_deg: f32) -> Mat3 {
    let (s, c) = heading_deg.to_radians().sin_cos();
    Mat3::from_cols(Vec3::new(c, s, 0.0), Vec3::new(-s, c, 0.0), Vec3::Z).transpose()
}

/// The editor's overlay: the published preview over the view, under the props' and races' own marks.
pub struct GhostOverlay;

impl Overlay for GhostOverlay {
    fn overlay(&mut self, s: &mut EditorState, ctx: &Context, painter: &Painter, rect: Rect) -> bool {
        if let Some(p) = published(ctx) {
            paint(s, &p, painter, rect);
        }
        false
    }
}

fn paint(s: &EditorState, p: &Preview, painter: &Painter, rect: Rect) {
    let o = crate::editor::overlay::Overlay::new(painter, &s.camera, rect);
    let world = &s.session.world;
    match p {
        Preview::Prop { key, solid, heading, stands, .. } => {
            let Some(sol) = world.solid_named(solid).and_then(|i| world.solids.get(i)) else { return };
            let (lo, hi) = (Vec3::from_array(sol.bbox_min), Vec3::from_array(sol.bbox_max));
            // The original's own heading is in the game's files: the placement the key names has it.
            let own = prop_ref(key)
                .and_then(|r| world.find_placement(&r))
                .and_then(|i| world.placements.get(i))
                .map(|pl| ob_assets::world::parts_of(pl.transform).1);
            let rot = heading.map(rotation_of).or(own).unwrap_or(Mat3::IDENTITY);
            for st in stands {
                let tr = ob_assets::world::transform_of(st.at, rot);
                let c = colour(st.role);
                o.box_outline(tr, lo, hi, c, if st.role == Role::Original { 1.5 } else { 2.0 });
                let top = tr.transform_point3((lo + hi) * 0.5 + Vec3::Z * ((hi.z - lo.z) * 0.5 + 0.5));
                o.label(top, role_word(st.role), c);
            }
            // A line from the original to where it went.
            if let (Some(a), Some(b)) = (
                stands.iter().find(|x| x.role == Role::Original),
                stands.iter().find(|x| x.role == Role::Yours),
            ) {
                o.polyline(&[a.at, b.at], false, colour(Role::Original), 1.0);
            }
        }
        Preview::Route { routes, .. } => {
            for r in routes {
                let c = colour(r.role);
                let pts: Vec<Vec3> =
                    r.points.iter().map(|q| q.extend(crate::editor::validate::ground(s, *q) + 0.3)).collect();
                o.polyline(&pts, false, c, if r.role == Role::Original { 2.0 } else { 3.0 });
                for (n, q) in pts.iter().enumerate() {
                    o.marker(*q, 5.0, c, rgb(tokens().page), Some(&(n + 1).to_string()));
                }
                if let Some(q) = pts.first() {
                    o.label(*q + Vec3::Z * 3.0, role_word(r.role), c);
                }
            }
        }
    }
}
