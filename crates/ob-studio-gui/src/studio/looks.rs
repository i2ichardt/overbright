//! The Looks workspace (docs/modding/studio-looks.md, "In Studio's window"; `ob://<mod>/@looks`, Ctrl+6): the
//! textures this mod paints, and a search over the region's textures (the Browser's), each with where it is used.
//! The index, the search and the work files are `ob_studio::browser` and `ob_studio::looks`; this is the page that
//! shows them and the buttons that do what `looks open` and `looks watch` do on the command line.
//!
//! The focus runs over the rows (the painted textures, then the search's results): ↑ ↓ / Tab move over them,
//! Enter / A opens the one it is on in the paint program, Ctrl+B repaints it from blank, Ctrl+P picks a texture
//! by clicking it in World's 3D view; typing searches. The pad's ◀ ▶ choose which of the three buttons A presses.

use std::collections::HashMap;
use std::path::Path;

use egui::{Align2, Pos2, Rect, Stroke, StrokeKind, pos2, vec2};
use ob_studio::browser::{Hit, Index, Kind, Query, Signature, TexFilter};
use ob_studio::looks::window::{Bench, Opener, SystemOpener, WatchState};
use ob_studio::looks::{self, Domain, Looks, Origin, TextureId};

use super::browser::{ROW_H, WIDE_FROM, frame_picture};
use super::changes::{small_button, thumb_image_at};
use super::draw;
use super::words;
use crate::editor::theme::{self, LABEL, TITLE, font, rgb, tokens};
use ob_assets::world::World;

const PIC: f32 = 26.0;
const PREVIEW: f32 = 176.0;
const TEX_PER_FRAME: usize = 8;
const TEX_THUMB_PX: u32 = 48;
const TEX_PREVIEW_PX: u32 = 256;
/// The status strip under the page (the watcher's words).
const STRIP_H: f32 = 26.0;

/// What the window gives the page for a frame: the loaded region and the open mod's files.
pub struct Source<'a> {
    pub region: &'a str,
    pub world: &'a World,
    pub mod_props: usize,
    /// The mod's folder and its editor folder (the work files and the images are in them).
    pub dir: &'a Path,
    pub edir: &'a Path,
    /// The mod's texture list (`looks.toml`) as the history holds it now.
    pub looks_text: Option<&'a str>,
}

/// What the page asks the window to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Act {
    /// Open a texture in the paint program (`blank`: "Repaint from blank").
    Open { id: TextureId, blank: bool },
    /// Go to World and wait for a click on a surface.
    Pick,
}

/// The three buttons, in the order ◀ ▶ walk them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Open,
    Blank,
    Pick,
}

impl Button {
    pub const ALL: [Button; 3] = [Button::Open, Button::Blank, Button::Pick];

    pub fn name(self) -> &'static str {
        match self {
            Button::Open => words::t(words::OPEN_IN_PAINT_PROGRAM),
            Button::Blank => words::t(words::REPAINT_FROM_BLANK),
            Button::Pick => words::t(words::PICK_IN_THE_3D_VIEW),
        }
    }
}

/// One row: a texture the mod paints or the search found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: TextureId,
    pub name: String,
    /// Where the mod's pixels started, when the mod paints it.
    pub painted: Option<Origin>,
    pub size: (u32, u32),
    /// Short "used by" words (`3 models`).
    pub used: String,
}

/// What the page drew where (the layout check).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    pub search: Option<Rect>,
    pub rows: Vec<Rect>,
    pub viewer: Option<Rect>,
    pub focus: Option<Rect>,
    pub buttons: Vec<Rect>,
    pub strip: Option<Rect>,
    pub pictures: Vec<Rect>,
}

pub struct Page {
    pub query: String,
    /// The focused row.
    pub focus: usize,
    /// The button the pad's A presses.
    pub button: Button,
    index: Option<(Signature, Index)>,
    rows: Vec<Row>,
    rows_for: Option<(Signature, String, String)>,
    looks: Looks,
    scroll: f32,
    pics: HashMap<String, Option<egui::TextureHandle>>,
    bench: Option<Bench>,
    /// What opens a work file (the system's image program; a test brings a stand-in).
    pub opener: Box<dyn Opener>,
    /// The last thing done or refused, for the status strip.
    pub note: Option<String>,
    pub last: Drawn,
}

impl std::fmt::Debug for Page {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "looks::Page({:?}, focus {})", self.query, self.focus)
    }
}

impl Default for Page {
    fn default() -> Page {
        Page::new()
    }
}

impl Page {
    pub fn new() -> Page {
        Page {
            query: String::new(),
            focus: 0,
            button: Button::Open,
            index: None,
            rows: vec![],
            rows_for: None,
            looks: Looks::default(),
            scroll: 0.0,
            pics: HashMap::new(),
            bench: None,
            opener: Box::new(SystemOpener),
            note: None,
            last: Drawn::default(),
        }
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn looks(&self) -> &Looks {
        &self.looks
    }

    pub fn index(&self) -> Option<&Index> {
        self.index.as_ref().map(|i| &i.1)
    }

    /// The watcher's state (None: nothing was opened yet).
    pub fn watch_state(&self) -> Option<WatchState> {
        self.bench.as_ref().map(|b| b.state())
    }

    /// The lines the focus runs over.
    pub fn lines(&self) -> usize {
        self.rows.len().max(1)
    }

    pub fn step_focus(&mut self, d: i32) -> bool {
        let last = self.lines().saturating_sub(1) as i32;
        let j = self.focus as i32 + d;
        if j < 0 || j > last {
            return false;
        }
        self.focus = j as usize;
        true
    }

    /// ◀ ▶ on the pad: the next or previous button.
    pub fn step_button(&mut self, d: i32) -> bool {
        let i = Button::ALL.iter().position(|b| *b == self.button).unwrap_or(0) as i32;
        self.button = Button::ALL[(i + d).rem_euclid(Button::ALL.len() as i32) as usize];
        true
    }

    pub fn focused(&self) -> Option<&Row> {
        self.rows.get(self.focus)
    }

    /// Enter / A: what the chosen button does for the focused row.
    pub fn activate(&self) -> Option<Act> {
        self.act_for(self.button)
    }

    fn act_for(&self, b: Button) -> Option<Act> {
        match b {
            Button::Pick => Some(Act::Pick),
            Button::Open => self.focused().map(|r| Act::Open { id: r.id, blank: false }),
            Button::Blank => self.focused().map(|r| Act::Open { id: r.id, blank: true }),
        }
    }

    /// Ctrl+B / Ctrl+P.
    pub fn blank_act(&self) -> Option<Act> {
        self.act_for(Button::Blank)
    }

    pub fn pick_act(&self) -> Option<Act> {
        self.act_for(Button::Pick)
    }

    /// The address bar's crumb after Looks: the focused texture.
    pub fn crumb(&self) -> Option<String> {
        self.focused().map(|r| if r.name.is_empty() { r.id.to_string() } else { r.name.clone() })
    }

    /// Show a texture: the search narrows to its hash and it is the focused row (a pick in the 3D view).
    pub fn select(&mut self, hash: u32) {
        self.query = format!("0x{hash:08X}");
        self.rows_for = None;
        self.focus = 0;
    }

    /// Make the index and the rows current for `src` and the query.
    pub fn ensure(&mut self, src: &Source) {
        let sig = Index::signature(src.region, src.world, src.mod_props);
        if self.index.as_ref().is_none_or(|i| i.0 != sig) {
            self.index = Some((sig.clone(), Index::build(src.region, src.world)));
            self.rows_for = None;
            self.pics.clear();
        }
        if self.bench.as_ref().is_none_or(|b| b.dir() != src.dir) {
            self.bench = None;
        }
        let text = src.looks_text.unwrap_or_default().to_string();
        if self.rows_for.as_ref().is_none_or(|r| r.0 != sig || r.1 != text || r.2 != self.query) {
            self.looks = Looks::parse(&text).unwrap_or_default();
            self.rows = self.make_rows();
            self.rows_for = Some((sig, text, self.query.clone()));
            self.scroll = 0.0;
        }
        self.focus = self.focus.min(self.rows.len().saturating_sub(1));
    }

    fn make_rows(&self) -> Vec<Row> {
        let Some(idx) = self.index() else { return vec![] };
        let words: Vec<String> = self.query.split_whitespace().map(str::to_ascii_lowercase).collect();
        let used = |hash: u32| words::models(idx.texture_of_hash(hash).map_or(0, |i| idx.textures[i].used_by.len()));
        let mut rows: Vec<Row> = self
            .looks
            .entries
            .values()
            .filter(|e| {
                let hay = format!("{} {}", e.name, e.id).to_ascii_lowercase();
                words.iter().all(|w| hay.contains(w.as_str()))
            })
            .map(|e| Row {
                id: e.id,
                name: e.name.clone(),
                painted: Some(e.origin),
                size: (e.width, e.height),
                used: used(e.id.hash),
            })
            .collect();
        if !self.query.trim().is_empty() {
            let q = Query { text: self.query.clone(), kind: Kind::Textures, textures: TexFilter::Any, ..Query::default() };
            for h in idx.search(&q) {
                let Hit::Texture(i) = h else { continue };
                let t = &idx.textures[i];
                if self.looks.entries.contains_key(&t.id()) {
                    continue;
                }
                rows.push(Row {
                    id: t.id(),
                    name: t.name.clone(),
                    painted: None,
                    size: (t.width, t.height),
                    used: used(t.hash),
                });
            }
        }
        rows
    }

    /// Open `id` in the paint program (the command line's `looks open`), and watch the work files (`looks watch`).
    /// The result is in [`note`](Self::note) (and returned for the window's verdict when it went wrong).
    pub fn open(&mut self, src: &Source, id: TextureId, blank: bool) -> Result<(), String> {
        let r = self.try_open(src, id, blank);
        self.note = Some(match &r {
            Ok(w) => w.clone(),
            Err(e) => e.clone(),
        });
        r.map(|_| ())
    }

    fn try_open(&mut self, src: &Source, id: TextureId, blank: bool) -> Result<String, String> {
        if id.domain != Domain::World {
            return Err(words::t(words::ONLY_WORLD_TEXTURES).into());
        }
        let looks = Looks::parse(src.looks_text.unwrap_or_default())?;
        if self.bench.as_ref().is_none_or(|b| b.dir() != src.dir) {
            self.bench = Some(Bench::new(src.dir, src.edir));
        }
        let bench = self.bench.as_mut().ok_or("no work files")?;
        let o = bench.open(&looks, id, src.world, blank, self.opener.as_ref())?;
        let name = if o.name.is_empty() { id.to_string() } else { o.name };
        Ok(words::opened_line(&name, &o.work_file.display().to_string()))
    }

    /// The picture of a texture, by `key` (made once; `make` runs at most `budget` times a frame).
    fn pic(
        &mut self,
        ctx: &egui::Context,
        key: &str,
        budget: &mut usize,
        make: impl FnOnce() -> Option<egui::ColorImage>,
    ) -> Option<egui::TextureId> {
        if let Some(t) = self.pics.get(key) {
            return t.as_ref().map(|t| t.id());
        }
        if *budget == 0 {
            return None;
        }
        *budget -= 1;
        let t = make().map(|i| ctx.load_texture(format!("looks-{key}"), i, egui::TextureOptions::NEAREST));
        let id = t.as_ref().map(|t| t.id());
        self.pics.insert(key.to_string(), t);
        id
    }

    /// The game's own picture of texture `hash`, at most `px` a side.
    fn original(&mut self, ctx: &egui::Context, src: &Source, hash: u32, px: u32, budget: &mut usize) -> Option<egui::TextureId> {
        let key = format!("g{px}:{hash:08x}");
        self.pic(ctx, &key, budget, || {
            src.world.textures.get(&hash).and_then(|t| thumb_image_at(t.width, t.height, &t.decode_rgba(), px))
        })
    }

    /// The mod's picture of a painted texture, at most `px` a side.
    fn mine(&mut self, ctx: &egui::Context, src: &Source, id: TextureId, px: u32, budget: &mut usize) -> Option<egui::TextureId> {
        let image = self.looks.entries.get(&id)?.image.clone();
        let key = format!("m{px}:{image}");
        let path = looks::work::store_path(src.edir, &image);
        self.pic(ctx, &key, budget, || {
            let bytes = std::fs::read(path).ok()?;
            let (w, h, rgba) = looks::decode_png(&bytes).ok()?;
            thumb_image_at(w, h, &rgba, px)
        })
    }

    /// Draw the page into the slab's `inner` rect. `focused`: the page has the keys' focus (its ring shows);
    /// `typing`: the search field takes the typed letters.
    pub fn draw(
        &mut self,
        ui: &mut egui::Ui,
        inner: Rect,
        focused: bool,
        typing: bool,
        src: Option<Source>,
    ) -> Option<Act> {
        let t = tokens();
        let p = ui.painter().clone();
        let mut drawn = Drawn::default();
        let mut act = None;
        if let Some(s) = &src {
            self.ensure(s);
        }
        let mut clip = p.clone();
        clip.set_clip_rect(inner);
        let sub = match (&src, self.index()) {
            (Some(_), Some(i)) => words::looks_sub(self.looks.entries.len(), i.textures.len(), &i.region),
            _ => String::new(),
        };
        let tg = clip.layout_no_wrap(words::t(words::LOOKS).into(), font(TITLE, 24.0), rgb(t.lime));
        let tw = tg.size().x;
        clip.galley(pos2(inner.left(), inner.top() + 14.0 - tg.size().y / 2.0), tg, rgb(t.lime));
        clip.text(pos2(inner.left() + tw + 16.0, inner.top() + 14.0), Align2::LEFT_CENTER, sub, font("body", 14.0), rgb(t.dim));
        let Some(src) = src else {
            clip.text(
                pos2(inner.left(), inner.top() + 60.0),
                Align2::LEFT_TOP,
                words::t(words::NO_MOD_OPEN_OPEN_ONE_FOR_LOOKS),
                font("body", 15.0),
                rgb(t.dim),
            );
            self.last = drawn;
            return None;
        };

        // The search field.
        let narrow = inner.width() < WIDE_FROM;
        let search = Rect::from_min_size(pos2(inner.left(), inner.top() + 36.0), vec2(inner.width().min(520.0), 28.0));
        let field = ui.put(
            search,
            egui::TextEdit::singleline(&mut self.query)
                .hint_text(words::SEARCH_TEXTURES_BY_NAME_OR_HASH)
                .font(font("body", 15.0))
                .desired_width(search.width()),
        );
        if typing && !field.has_focus() {
            field.request_focus();
        }
        drawn.search = Some(search);

        // The list and the viewer, with the watcher's strip under them.
        let strip = Rect::from_min_max(pos2(inner.left(), inner.bottom() - STRIP_H), inner.max);
        let top = search.bottom() + 12.0;
        let body = Rect::from_min_max(pos2(inner.left(), top), pos2(inner.right(), strip.top() - 8.0));
        let (list, viewer) = if narrow {
            let vh = (body.height() * 0.5).clamp(150.0, 230.0);
            (
                Rect::from_min_max(body.min, pos2(body.right(), body.bottom() - vh - 8.0)),
                Rect::from_min_max(pos2(body.left(), body.bottom() - vh), body.max),
            )
        } else {
            let split = inner.left() + (inner.width() * 0.46).min(600.0);
            (
                Rect::from_min_max(body.min, pos2(split, body.bottom())),
                Rect::from_min_max(pos2(split + 20.0, body.top()), body.max),
            )
        };
        self.list(ui, &list, focused, &src, &mut drawn, &mut act);
        self.viewer(ui, &viewer, focused, &src, &mut drawn, &mut act);
        self.strip(ui, strip, &mut drawn);
        self.last = drawn;
        act
    }

    fn list(&mut self, ui: &mut egui::Ui, list: &Rect, focused: bool, src: &Source, drawn: &mut Drawn, act: &mut Option<Act>) {
        let t = tokens();
        let p = ui.painter().clone();
        let mut clip = p.clone();
        clip.set_clip_rect(*list);
        if self.rows.is_empty() {
            let line = if self.query.trim().is_empty() { words::t(words::NOTHING_PAINTED_YET) } else { words::t(words::NO_TEXTURE_MATCHES) };
            clip.text(pos2(list.left() + 4.0, list.top() + 8.0), Align2::LEFT_TOP, line, font("body", 15.0), rgb(t.dim));
            return;
        }
        let rows_visible = (list.height() / ROW_H).floor().max(1.0);
        let content = self.rows.len() as f32 * ROW_H;
        if ui.rect_contains_pointer(*list) {
            self.scroll -= ui.input(|i| i.smooth_scroll_delta.y);
        }
        let fi = self.focus as f32;
        if (fi + 1.0) * ROW_H - self.scroll > list.height() {
            self.scroll = (fi + 1.0) * ROW_H - list.height();
        }
        if fi * ROW_H < self.scroll {
            self.scroll = fi * ROW_H;
        }
        self.scroll = self.scroll.clamp(0.0, (content - list.height()).max(0.0));
        let first = (self.scroll / ROW_H).floor() as usize;
        let last = (first + rows_visible as usize + 2).min(self.rows.len());
        let mut budget = TEX_PER_FRAME;
        for k in first..last {
            let row = self.rows[k].clone();
            let y = list.top() + k as f32 * ROW_H - self.scroll;
            let r = Rect::from_min_size(pos2(list.left(), y), vec2(list.width(), ROW_H - 2.0));
            let is_focus = self.focus == k;
            let resp = ui.interact(r.intersect(*list), egui::Id::new(("looks-row", k)), egui::Sense::click());
            if resp.hovered() {
                clip.rect_filled(r, 6.0, theme::over(t.hover, t.slab.over(t.page)));
            }
            if is_focus && focused {
                clip.rect_stroke(r, 6.0, Stroke::new(2.0, rgb(t.lime)), StrokeKind::Inside);
                drawn.focus = Some(r);
            } else if is_focus {
                clip.rect_filled(r, 6.0, theme::over(t.pressed, t.slab.over(t.page)));
            }
            if resp.clicked() {
                self.focus = k;
            }
            if resp.double_clicked() {
                *act = Some(Act::Open { id: row.id, blank: false });
            }
            let pic = Rect::from_min_size(pos2(r.left() + 6.0, r.center().y - PIC / 2.0), vec2(PIC, PIC));
            let tid = match row.painted {
                Some(_) => self.mine(ui.ctx(), src, row.id, TEX_THUMB_PX, &mut budget),
                None => None,
            }
            .or_else(|| self.original(ui.ctx(), src, row.id.hash, TEX_THUMB_PX, &mut budget));
            frame_picture(&clip, pic, tid, false);
            let tag = match row.painted {
                Some(o) if o.derived() => words::t(words::DERIVED),
                Some(_) => words::t(words::YOUR_OWN),
                None => "",
            };
            let used_w = clip.layout_no_wrap(row.used.clone(), font("body", 13.0), rgb(t.dim)).size().x;
            let tag_w = if tag.is_empty() { 0.0 } else { clip.layout_no_wrap(tag.into(), font(LABEL, 12.0), rgb(t.dim)).size().x + 12.0 };
            let name = if row.name.is_empty() { row.id.to_string() } else { row.name.clone() };
            let text_x = pic.right() + 10.0;
            let mut nc = clip.clone();
            nc.set_clip_rect(
                Rect::from_min_max(pos2(text_x - 2.0, r.top()), pos2(r.right() - used_w - tag_w - 18.0, r.bottom())).intersect(*list),
            );
            nc.text(pos2(text_x, r.center().y), Align2::LEFT_CENTER, name, font("body", 15.0), rgb(t.ink));
            clip.text(pos2(r.right() - 8.0, r.center().y), Align2::RIGHT_CENTER, &row.used, font("body", 13.0), rgb(t.dim));
            if !tag.is_empty() {
                clip.text(
                    pos2(r.right() - 12.0 - used_w, r.center().y),
                    Align2::RIGHT_CENTER,
                    tag,
                    font(LABEL, 12.0),
                    rgb(if row.painted == Some(Origin::Game) { t.warn } else { t.dim }),
                );
            }
            if list.expand(1.0).contains_rect(r) {
                drawn.rows.push(r);
            }
        }
        if budget < TEX_PER_FRAME {
            ui.ctx().request_repaint();
        }
    }

    fn viewer(&mut self, ui: &mut egui::Ui, r: &Rect, focused: bool, src: &Source, drawn: &mut Drawn, act: &mut Option<Act>) {
        let t = tokens();
        let p = ui.painter().clone();
        let mut clip = p.clone();
        clip.set_clip_rect(*r);
        drawn.viewer = Some(*r);
        let pad = 10.0;
        let row = self.focused().cloned();
        // The buttons come first, so the rest knows how much room is left (they wrap to a second line).
        let mut bx = r.left() + pad;
        let mut by = r.bottom() - 26.0;
        let mut btns: Vec<(Button, Rect)> = vec![];
        for b in Button::ALL {
            let w = clip.layout_no_wrap(b.name().into(), font(LABEL, 14.0), rgb(t.ink)).size().x + 24.0;
            if bx + w > r.right() - 4.0 && bx > r.left() + pad {
                bx = r.left() + pad;
                by -= 28.0;
            }
            btns.push((b, Rect::from_min_size(pos2(bx, by), vec2(w, 24.0))));
            bx += w + 8.0;
        }
        let top_of_buttons = btns.iter().map(|b| b.1.top()).fold(f32::MAX, f32::min);
        for (b, br) in &btns {
            let on = focused && self.button == *b;
            let enabled = *b == Button::Pick || row.is_some();
            let resp = ui.put(*br, small_button(b.name(), on).sense(if enabled { egui::Sense::click() } else { egui::Sense::hover() }));
            if on {
                clip.rect_stroke(br.expand(2.0), 5.0, Stroke::new(2.0, rgb(t.lime)), StrokeKind::Outside);
            }
            if resp.clicked() && enabled {
                self.button = *b;
                *act = self.act_for(*b);
            }
            drawn.buttons.push(*br);
        }
        let Some(row) = row else {
            clip.text(
                pos2(r.left() + pad, r.top() + pad),
                Align2::LEFT_TOP,
                words::t(words::CHOOSE_A_TEXTURE_TO_SEE_IT),
                font("body", 15.0),
                rgb(t.dim),
            );
            return;
        };
        let idx_info = self.index().and_then(|ix| {
            let i = ix.texture_of_hash(row.id.hash)?;
            let used = ix.texture_used(i);
            let secs = ix.texture_sections(i);
            Some((used, secs))
        });
        // The two pictures: the game's original and the mod's, side by side.
        let room_h = (top_of_buttons - r.top() - pad * 2.0 - 22.0).max(40.0);
        let side = PREVIEW.min(room_h).min(((r.width() * 0.56) - pad * 2.0 - 8.0) / 2.0).max(56.0);
        let ctx = ui.ctx().clone();
        let mut budget = 2;
        let orig = self.original(&ctx, src, row.id.hash, TEX_PREVIEW_PX, &mut budget);
        let mine = match row.painted {
            Some(_) => self.mine(&ctx, src, row.id, TEX_PREVIEW_PX, &mut budget),
            None => None,
        };
        let o_rect = Rect::from_min_size(pos2(r.left() + pad, r.top() + pad + 20.0), vec2(side, side));
        let m_rect = Rect::from_min_size(o_rect.right_top() + vec2(8.0, 0.0), vec2(side, side));
        clip.text(o_rect.left_top() - vec2(0.0, 4.0), Align2::LEFT_BOTTOM, words::t(words::ORIGINAL), font(LABEL, 13.0), rgb(t.dim));
        clip.text(m_rect.left_top() - vec2(0.0, 4.0), Align2::LEFT_BOTTOM, words::t(words::THIS_MOD), font(LABEL, 13.0), rgb(t.dim));
        frame_picture(&clip, o_rect, orig, false);
        frame_picture(&clip, m_rect, mine, false);
        if row.painted.is_none() {
            clip.text(m_rect.center(), Align2::CENTER_CENTER, words::t(words::NOT_PAINTED_YET), font("body", 13.0), rgb(t.dim));
        } else if mine.is_none() {
            super::browser::no_picture_mark(&clip, m_rect, rgb(t.dim));
        }
        // The blank canvas's faint guide over the mod's picture (made from the original's pixels, only ever drawn).
        if row.painted == Some(Origin::Blank)
            && let Some(o) = src.world.textures.get(&row.id.hash)
            && let Some(g) = looks::guide::outline(o.width, o.height, &o.decode_rgba())
            && let Some(img) = thumb_image_at(o.width, o.height, &g, TEX_PREVIEW_PX)
        {
            let key = format!("guide:{:08x}", row.id.hash);
            if !self.pics.contains_key(&key) {
                let h = ctx.load_texture(format!("looks-{key}"), img, egui::TextureOptions::LINEAR);
                self.pics.insert(key.clone(), Some(h));
            }
            if let Some(Some(h)) = self.pics.get(&key) {
                clip.image(h.id(), m_rect.shrink(1.0), Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)), egui::Color32::WHITE);
            }
        }
        drawn.pictures.push(o_rect);
        drawn.pictures.push(m_rect);
        // The words, right of the pictures (under them when the viewer is too narrow for both).
        let tx = m_rect.right() + 16.0;
        let text_w = (r.right() - pad - tx).max(40.0);
        let mut y = r.top() + pad;
        let g = clip.layout(
            if row.name.is_empty() { row.id.to_string() } else { row.name.clone() },
            draw::label_font(18.0),
            rgb(t.lime),
            text_w,
        );
        let h = g.size().y;
        clip.galley(pos2(tx, y), g, rgb(t.lime));
        y += h + 4.0;
        let mut line = |clip: &egui::Painter, text: &str, size: f32, col: egui::Color32, y: &mut f32| {
            if *y + 16.0 > top_of_buttons {
                return;
            }
            let g = clip.layout(text.to_string(), font("body", size), col, text_w);
            let h = g.size().y;
            clip.galley(pos2(tx, *y), g, col);
            *y += h + 4.0;
        };
        line(&clip, &words::texture_line(row.size.0, row.size.1, &row.id.to_string()), 13.0, rgb(t.dim), &mut y);
        match &idx_info {
            Some((used, secs)) => {
                line(&clip, used, 14.0, rgb(t.ink), &mut y);
                if !secs.is_empty() {
                    line(&clip, &words::seen_in(secs.iter().map(|s| s.0.to_string()).collect::<Vec<_>>(), secs.len()), 14.0, rgb(t.ink), &mut y);
                }
            }
            None => line(&clip, words::t(words::NOT_IN_THIS_REGION), 14.0, rgb(t.dim), &mut y),
        }
        // Where the pixels came from, and the warning before sharing.
        match row.painted {
            Some(Origin::Game) => line(&clip, words::t(words::MADE_FROM_THE_GAME_S_PIXELS), 14.0, rgb(t.warn), &mut y),
            Some(Origin::Blank) => line(&clip, words::t(words::YOUR_OWN_PIXELS), 14.0, rgb(t.ink), &mut y),
            None => {}
        }
        if let Some(f) = self.bench.as_ref().and_then(|b| b.work_file(row.id)) {
            let rel = f.strip_prefix(src.dir).unwrap_or(&f).display().to_string().replace('\\', "/");
            line(&clip, &words::work_file_line(&rel), 13.0, rgb(t.dim), &mut y);
        }
    }

    /// The watcher's words: watching, the last take-in, what went wrong, or the last thing done.
    fn strip(&mut self, ui: &mut egui::Ui, strip: Rect, drawn: &mut Drawn) {
        use ob_look::lamp::Mark;
        let t = tokens();
        let p = ui.painter().clone();
        let mut clip = p.clone();
        clip.set_clip_rect(strip);
        drawn.strip = Some(strip);
        let st = self.watch_state();
        let (mark, text) = match (&st, &self.note) {
            (Some(s), _) if s.error.is_some() => (Mark::Error, words::watch_error(s.error.as_deref().unwrap_or_default())),
            (Some(s), _) if s.running => {
                let last = s.last.as_ref().map(|l| format!("{} {}", l.id, l.words));
                (Mark::Ok, words::watching_line(last.as_deref()))
            }
            (Some(_), _) => (Mark::Warn, words::t(words::NOT_WATCHING).to_string()),
            (None, Some(n)) => (Mark::Info, n.clone()),
            (None, None) => (Mark::Info, words::t(words::OPEN_A_TEXTURE_TO_WATCH).to_string()),
        };
        draw::lamp(&p, pos2(strip.left() + 10.0, strip.center().y), 10.0, mark, 0.0);
        clip.text(pos2(strip.left() + 26.0, strip.center().y), Align2::LEFT_CENTER, text, font("body", 13.0), rgb(t.ink));
    }
}
