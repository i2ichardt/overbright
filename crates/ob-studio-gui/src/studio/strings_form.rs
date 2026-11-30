//! The Strings tab's two dialogs (Data page, docs/modding/studio.md "Strings"): **Add language** (a name; the language
//! starts on the English strings, written to the mod as `strings addlanguage` writes it) and **Add string** (a label
//! or a hash, and the text in each language). Made the way the New mod dialog is, and written through the same code as
//! the command line (`ob_studio::strings`), each as one step of the mod's history that Ctrl+Z takes back.
//!
//! Keys and pad: Tab / ↓ and Shift+Tab / ↑ (D-pad) move between the controls; ← → (D-pad) pick the language of the
//! text in Add string; Enter / A takes the focused one (in a field: Add); Esc / B cancels. Ctrl+Shift+L and
//! Ctrl+Shift+N open the dialogs on the Strings tab; the pad opens them from the X menu.

use std::path::PathBuf;

use egui::{Align2, Color32, CornerRadius, Rect, RichText, Stroke, StrokeKind, UiBuilder, pos2, vec2};
use ob_look::lamp::Mark;
use ob_studio::strings as st;

use crate::editor::theme::{self, TITLE, font, rgb, tokens};

use super::draw;
use super::words;

/// The height of one row of language chips.
const CHIP_ROW: f32 = 34.0;

/// Where each language's chip goes in a row `width` wide: (row, offset in the row, chip width). A chip that does not fit
/// the row starts the next one, so every language has a place.
fn chip_slots(p: &egui::Painter, languages: &[String], width: f32) -> Vec<(usize, f32, f32)> {
    let (mut row, mut x) = (0, 0.0);
    languages
        .iter()
        .map(|l| {
            let w = p.layout_no_wrap(l.clone(), draw::label_font(14.0), rgb(tokens().ink)).size().x + 20.0;
            if x > 0.0 && x + w > width {
                row += 1;
                x = 0.0;
            }
            let at = (row, x, w);
            x += w + 4.0;
            at
        })
        .collect()
}

/// What the dialog does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Language,
    String,
}

/// The dialog's controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The language's name, or the string's label.
    Name,
    /// Add string: which language the text below is for.
    Language,
    Text,
    Add,
    Cancel,
}

/// What the dialog asks of the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Write the language the mod adds.
    AddLanguage(st::NewLanguage),
    /// Write the string in these languages: (language, text).
    AddString {
        label: String,
        texts: Vec<(String, String)>,
    },
    Cancel,
}

/// The open dialog.
#[derive(Clone, Debug)]
pub struct Dialog {
    pub mode: Mode,
    pub name: String,
    /// Add string: the languages and the text typed for each.
    pub languages: Vec<String>,
    pub texts: Vec<String>,
    pub lang: usize,
    pub focus: usize,
    /// Add was tried: a refusal shows even for nothing typed.
    pub tried: bool,
    /// Why the last Add did not write (the history's reasons).
    pub failed: Option<String>,
    /// The game's own languages (a language the game has cannot be added) and the mod's folder.
    game_languages: Vec<String>,
    dir: PathBuf,
}

impl Dialog {
    /// Add language on the mod in `dir`.
    pub fn language(game_languages: Vec<String>, dir: PathBuf) -> Dialog {
        Dialog {
            mode: Mode::Language,
            name: String::new(),
            languages: vec![],
            texts: vec![],
            lang: 0,
            focus: 0,
            tried: false,
            failed: None,
            game_languages,
            dir,
        }
    }

    /// Add string, in `languages`, starting on `first`.
    pub fn string(languages: Vec<String>, first: &str) -> Dialog {
        let lang = languages.iter().position(|l| l.eq_ignore_ascii_case(first)).unwrap_or(0);
        let texts = vec![String::new(); languages.len()];
        Dialog { mode: Mode::String, languages, texts, lang, ..Dialog::language(vec![], PathBuf::new()) }
    }

    /// The controls, in their order.
    pub fn parts(&self) -> &'static [Part] {
        match self.mode {
            Mode::Language => &[Part::Name, Part::Add, Part::Cancel],
            Mode::String => &[Part::Name, Part::Language, Part::Text, Part::Add, Part::Cancel],
        }
    }

    pub fn part(&self) -> Part {
        let p = self.parts();
        p[self.focus.min(p.len() - 1)]
    }

    /// Tab / arrows / D-pad: the next or previous control (wraps).
    pub fn step(&mut self, d: i32) {
        let n = self.parts().len() as i32;
        self.focus = (self.focus as i32 + d).rem_euclid(n) as usize;
    }

    /// ← → on the language: the next or previous one (wraps). False when the focus is not on it.
    pub fn pick(&mut self, d: i32) -> bool {
        if self.part() != Part::Language || self.languages.is_empty() {
            return false;
        }
        self.lang = (self.lang as i32 + d).rem_euclid(self.languages.len() as i32) as usize;
        true
    }

    /// What would be written, or why not.
    pub fn check(&self) -> Result<Ask, String> {
        match self.mode {
            Mode::Language => {
                st::new_language(&self.name, &self.game_languages, &self.dir).map(Ask::AddLanguage).map_err(|r| r.why)
            }
            Mode::String => {
                let label = self.name.trim();
                if label.is_empty() {
                    return Err(words::t(words::STRING_TYPE_FIRST).into());
                }
                let key = format!("{}:{label}", st::KIND);
                if st::hash_of_key(&key).is_none() {
                    return Err(words::t(words::STRING_NOT_A_LABEL).into());
                }
                let texts: Vec<(String, String)> = self
                    .languages
                    .iter()
                    .zip(&self.texts)
                    .filter(|(_, t)| !t.is_empty())
                    .map(|(l, t)| (l.clone(), t.clone()))
                    .collect();
                if texts.is_empty() {
                    return Err(words::t(words::STRING_NEEDS_TEXT).into());
                }
                Ok(Ask::AddString { label: label.to_string(), texts })
            }
        }
    }

    /// Enter / A: what the focused control does.
    pub fn activate(&mut self) -> Option<Ask> {
        match self.part() {
            Part::Cancel => Some(Ask::Cancel),
            Part::Language => {
                self.pick(1);
                None
            }
            _ => self.try_add(),
        }
    }

    /// Add: what to write, or nothing (the refusal shows).
    pub fn try_add(&mut self) -> Option<Ask> {
        self.tried = true;
        self.failed = None;
        self.check().ok()
    }

    fn title(&self) -> &'static str {
        match self.mode {
            Mode::Language => words::t(words::ADD_LANGUAGE),
            Mode::String => words::t(words::ADD_STRING),
        }
    }

    /// Draw it over `screen` (a card in the middle, the window dimmed). `focused`: a key or a pad is used, so the
    /// focused control is ringed.
    pub fn draw(&mut self, ui: &mut egui::Ui, screen: Rect, focused: bool) -> Option<Ask> {
        let t = tokens();
        let mut ask = None;
        let check = self.check();
        let area = egui::Area::new(egui::Id::unique("studio.strings-form"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .fade_in(false)
            .interactable(true);
        area.show(ui.ctx(), |ui| {
            let p = ui.painter().clone();
            p.rect_filled(screen, 0.0, Color32::from_black_alpha(150));
            let _ = draw::named(
                ui.interact(screen, egui::Id::unique("studio.strings-form.scrim"), egui::Sense::click()),
                self.title(),
            );
            let w = (screen.width() - 48.0).min(560.0);
            let field_w = w - 48.0;
            let string = self.mode == Mode::String;
            // Title and line, the name, (language and text,) the check, the buttons.
            // The language chips run on to more rows when they do not fit one: every language shows.
            let slots = if string { chip_slots(&p, &self.languages, field_w) } else { vec![] };
            let extra = slots.last().map_or(0.0, |s| s.0 as f32 * CHIP_ROW);
            let h = 60.0 + 26.0 + 70.0 + if string { 2.0 * 70.0 + extra } else { 0.0 } + 46.0 + 56.0;
            let card = Rect::from_center_size(screen.center(), vec2(w, h));
            let under = t.dialog;
            p.rect_filled(card, 8.0, rgb(under));
            p.rect_filled(
                Rect::from_min_size(card.min, vec2(4.0, card.height())),
                CornerRadius { nw: 8, sw: 8, ne: 0, se: 0 },
                rgb(t.lime),
            );
            p.text(
                card.left_top() + vec2(24.0, 32.0),
                Align2::LEFT_CENTER,
                self.title(),
                font(TITLE, 22.0),
                rgb(t.ink),
            );
            let line = if string { words::t(words::ADD_STRING_LINE) } else { words::t(words::ADD_LANGUAGE_LINE) };
            let mut clip = p.clone();
            clip.set_clip_rect(Rect::from_min_max(
                card.left_top() + vec2(24.0, 48.0),
                pos2(card.right() - 16.0, card.top() + 76.0),
            ));
            clip.text(card.left_top() + vec2(24.0, 62.0), Align2::LEFT_CENTER, line, font("body", 14.0), rgb(t.dim));
            let mut y = card.top() + 86.0;
            // One field: its caption above, the box, the ring when it has the keys.
            let parts = self.parts();
            let mut field = |ui: &mut egui::Ui,
                             y: f32,
                             part: Part,
                             caption: &str,
                             text: &mut String,
                             hint: &str,
                             focus: &mut usize,
                             limit: usize| {
                p.text(pos2(card.left() + 24.0, y + 8.0), Align2::LEFT_CENTER, caption, font("body", 14.0), rgb(t.dim));
                let r = Rect::from_min_size(pos2(card.left() + 24.0, y + 20.0), vec2(field_w, 36.0));
                p.rect_filled(r, 4.0, theme::over(t.field, under));
                p.rect_stroke(r, 4.0, Stroke::new(1.0, theme::over(t.field_edge, under)), StrokeKind::Inside);
                let te = egui::TextEdit::singleline(text)
                    .frame(egui::Frame::NONE)
                    .font(font("body", 15.0))
                    .char_limit(limit)
                    .hint_text(RichText::new(hint).color(rgb(t.placeholder)));
                let resp = ui.put(r.shrink2(vec2(10.0, 6.0)), te);
                let i = parts.iter().position(|x| *x == part).unwrap_or(0);
                if resp.gained_focus() || resp.clicked() {
                    *focus = i;
                }
                if *focus == i && !resp.has_focus() {
                    resp.request_focus();
                }
                if *focus == i && focused {
                    p.rect_stroke(r.expand(2.0), 6.0, Stroke::new(2.0, rgb(t.lime)), StrokeKind::Outside);
                }
            };
            let mut focus = self.focus;
            let caption = if string { words::t(words::STRING_LABEL) } else { words::t(words::LANGUAGE_NAME) };
            let hint = if string { words::t(words::STRING_LABEL_HINT) } else { words::t(words::LANGUAGE_NAME_HINT) };
            let mut name = std::mem::take(&mut self.name);
            field(ui, y, Part::Name, caption, &mut name, hint, &mut focus, 80);
            self.name = name;
            y += 70.0;
            if string {
                // The language the text is for: chips, each a click; ← → on the row.
                p.text(
                    pos2(card.left() + 24.0, y + 8.0),
                    Align2::LEFT_CENTER,
                    words::t(words::STRING_LANGUAGE),
                    font("body", 14.0),
                    rgb(t.dim),
                );
                for (i, l) in self.languages.iter().enumerate() {
                    let (row, off, w) = slots[i];
                    let r = Rect::from_min_size(
                        pos2(card.left() + 24.0 + off, y + 20.0 + row as f32 * CHIP_ROW),
                        vec2(w, 30.0),
                    );
                    let on = i == self.lang;
                    let has = !self.texts[i].is_empty();
                    if on && focus == 1 && focused {
                        p.rect_filled(r, 4.0, rgb(t.lime));
                    } else if on {
                        p.rect_filled(r, 4.0, theme::over(t.pressed, under));
                    }
                    let col = if on && focus == 1 && focused {
                        t.on_play
                    } else if on || has {
                        t.lime
                    } else {
                        t.ink
                    };
                    p.text(r.center(), Align2::CENTER_CENTER, l, draw::label_font(14.0), rgb(col));
                    let resp = draw::named(
                        ui.interact(r, egui::Id::unique(("studio.strings-form.lang", i)), egui::Sense::click()),
                        l.clone(),
                    );
                    if resp.clicked() {
                        self.lang = i;
                        focus = 1;
                    }
                }
                y += 70.0 + extra;
                let i = self.lang.min(self.texts.len().saturating_sub(1));
                let mut text = std::mem::take(&mut self.texts[i]);
                field(ui, y, Part::Text, words::t(words::STRING_TEXT), &mut text, "", &mut focus, 4096);
                self.texts[i] = text;
                y += 70.0;
            }
            self.focus = focus;
            // The check: what is written, or why not (nothing typed yet is only said after Add).
            let (mark, line) = match (&check, &self.failed) {
                (_, Some(f)) => (Mark::Error, f.clone()),
                (Ok(Ask::AddLanguage(a)), None) => (Mark::Ok, format!("{} {}", words::t(words::LANGUAGE_GOES), a.file)),
                (Ok(Ask::AddString { texts, .. }), None) => (
                    Mark::Ok,
                    format!(
                        "{} {}",
                        words::t(words::STRING_GOES),
                        texts.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(", ")
                    ),
                ),
                (Ok(Ask::Cancel), None) => (Mark::Info, String::new()),
                (Err(e), None) if !self.tried && self.name.trim().is_empty() => (Mark::Info, e.clone()),
                (Err(e), None) => (Mark::Error, e.clone()),
            };
            draw::lamp(&p, pos2(card.left() + 34.0, y + 12.0), 11.0, mark, 0.0);
            let mut clip = p.clone();
            clip.set_clip_rect(Rect::from_min_max(pos2(card.left() + 48.0, y), pos2(card.right() - 16.0, y + 26.0)));
            clip.text(pos2(card.left() + 48.0, y + 12.0), Align2::LEFT_CENTER, line, font("body", 14.0), rgb(t.ink));
            y += 46.0;
            let buttons = Rect::from_min_size(pos2(card.left() + 24.0, y), vec2(field_w, 40.0));
            ui.scope_builder(UiBuilder::new().max_rect(buttons), |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().button_padding = vec2(18.0, 8.0);
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let c = ui
                        .add_enabled(check.is_ok(), theme::main_action(words::t(words::ADD)).min_size(vec2(0.0, 36.0)));
                    let x = ui.add(draw::pill(ob_look::words::t(ob_look::words::CANCEL)));
                    for (part, resp) in [(Part::Add, &c), (Part::Cancel, &x)] {
                        if self.part() == part && focused {
                            p.rect_stroke(
                                resp.rect.expand(3.0),
                                8.0,
                                Stroke::new(2.0, rgb(t.lime)),
                                StrokeKind::Outside,
                            );
                        }
                    }
                    if c.clicked() {
                        self.focus = self.parts().iter().position(|x| *x == Part::Add).unwrap_or(0);
                        ask = self.try_add();
                    }
                    if x.clicked() {
                        ask = Some(Ask::Cancel);
                    }
                });
            });
        });
        ask
    }
}
