//! The Looks page: its rows, the paint program's hand-off (with a stand-in program, never a real one) and layout, on a
//! small synthetic region (no game files).

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use ob_formats::formats::texture::{Blend, PixelFormat, Scroll, Texture};
use ob_studio::looks::window::Opener;
use ob_studio::looks::{Domain, Entry, Looks, Origin, TextureId};

use super::Studio;
use super::looks::{Act, Button, Page, Source};
use super::shot::{frames, raw_input};
use super::workspace::Workspace;
use ob_assets::world::World;

fn region() -> World {
    let mut w = World::flat(100.0);
    for k in 0..3u32 {
        w.textures.insert(
            10 + k,
            Texture {
                name: format!("TEX_{k}"),
                hash: 10 + k,
                width: 4,
                height: 4,
                format: PixelFormat::Rgba8,
                mip_count: 1,
                data: vec![200u8; 64].into(),
                palette: vec![],
                alpha_test: false,
                blend: Blend::None,
                rendering_order: 0,
                late_buckets: false,
                scroll: Scroll::default(),
            },
        );
    }
    w
}

fn id(h: u32) -> TextureId {
    TextureId::new(Domain::World, h)
}

fn looks_text(origin: Origin) -> String {
    let mut l = Looks::default();
    l.entries.insert(
        id(11),
        Entry { id: id(11), name: "TEX_1".into(), origin, image: "0123456789abcdef".into(), width: 4, height: 4 },
    );
    l.write()
}

#[derive(Default, Clone)]
struct Rec(Arc<Mutex<Vec<PathBuf>>>);

impl Opener for Rec {
    fn open(&self, p: &Path) -> Result<(), String> {
        self.0.lock().unwrap().push(p.to_path_buf());
        Ok(())
    }
}

fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ob-studio-looks-{tag}-{}", std::process::id())).join("m");
    let _ = std::fs::remove_dir_all(d.parent().unwrap());
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(ob_map::tools::map::store::FILE), "overbright-map 1\nname = M\n").unwrap();
    d
}

fn src<'a>(w: &'a World, d: &'a Path, e: &'a Path, text: Option<&'a str>) -> Source<'a> {
    Source { region: "L4RA", world: w, mod_props: 0, dir: d, edir: e, looks_text: text }
}

#[test]
fn rows_are_the_painted_textures_then_the_search_and_say_where_they_are_from() {
    let w = region();
    let d = dir("rows");
    let e = d.join(".editor");
    let text = looks_text(Origin::Game);
    let mut p = Page::new();
    p.ensure(&src(&w, &d, &e, Some(&text)));
    assert_eq!(p.rows().len(), 1, "no search: only what the mod paints");
    assert_eq!(p.rows()[0].painted, Some(Origin::Game));
    p.query = "tex".into();
    p.ensure(&src(&w, &d, &e, Some(&text)));
    let names: Vec<_> = p.rows().iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["TEX_1", "TEX_0", "TEX_2"], "the painted one once, first");
    assert_eq!(p.rows()[1].used, "unused");
    p.query = "0x0000000C".into();
    p.ensure(&src(&w, &d, &e, Some(&text)));
    assert_eq!(p.rows().len(), 1);
    assert_eq!(p.rows()[0].id, id(12));
    let _ = std::fs::remove_dir_all(d.parent().unwrap());
}

#[test]
fn keys_and_pad_reach_the_three_buttons() {
    let w = region();
    let d = dir("keys");
    let e = d.join(".editor");
    let mut p = Page::new();
    p.query = "tex".into();
    p.ensure(&src(&w, &d, &e, None));
    assert_eq!(p.activate(), Some(Act::Open { id: id(10), blank: false }));
    assert!(p.step_focus(1));
    assert_eq!(p.blank_act(), Some(Act::Open { id: id(11), blank: true }));
    assert_eq!(p.pick_act(), Some(Act::Pick));
    p.step_button(1);
    assert_eq!(p.button, Button::Blank);
    assert_eq!(p.activate(), Some(Act::Open { id: id(11), blank: true }));
    p.step_button(1);
    assert_eq!(p.activate(), Some(Act::Pick));
    p.select(12);
    p.ensure(&src(&w, &d, &e, None));
    assert_eq!(p.focused().map(|r| r.id), Some(id(12)), "a picked texture is the focused row");
    let _ = std::fs::remove_dir_all(d.parent().unwrap());
}

#[test]
fn opening_uses_the_stand_in_program_and_shows_watching() {
    let w = region();
    let d = dir("open");
    let e = d.join(".editor");
    let rec = Rec::default();
    let mut p = Page::new();
    p.opener = Box::new(rec.clone());
    p.ensure(&src(&w, &d, &e, None));
    p.open(&src(&w, &d, &e, None), id(10), false).unwrap();
    let opened = rec.0.lock().unwrap().clone();
    assert_eq!(opened, [d.join("work/looks/world/TEX_0.png")]);
    assert!(opened[0].is_file());
    assert!(p.watch_state().is_some_and(|s| s.running));
    assert!(p.note.as_deref().is_some_and(|n| n.contains("TEX_0")));
    // A texture the game does not have is said.
    assert!(p.open(&src(&w, &d, &e, None), id(99), false).is_err());
    assert!(p.open(&src(&w, &d, &e, None), TextureId::new(Domain::Car, 10), false).is_err());
    drop(p);
    let _ = std::fs::remove_dir_all(d.parent().unwrap());
}

#[test]
fn ctrl_6_opens_looks_and_it_draws_without_a_mod() {
    let d = dir("ctrl6");
    let mut s = Studio::new(d.parent().unwrap().to_path_buf(), Some("m"));
    frames(&mut s, (1280, 800), 1.0, 1);
    let key = egui::Event::Key {
        key: egui::Key::Num6,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers { ctrl: true, command: true, ..Default::default() },
    };
    s.frame(raw_input((1280, 800), 1.0, 0, vec![key]));
    assert_eq!(s.nav.workspace, Workspace::Looks);
    assert_eq!(s.address().to_string(), "ob://m/@looks");
    let (_, l) = frames(&mut s, (960, 600), 1.0, 2);
    assert!(l.problems().is_empty(), "{:?}", l.problems());
    let _ = std::fs::remove_dir_all(d.parent().unwrap());
}

#[test]
fn it_draws_inside_its_slab_at_each_size() {
    let w = region();
    let d = dir("matrix");
    let e = d.join(".editor");
    let text = looks_text(Origin::Game);
    let mut drawn = 0;
    let report = ob_testkit::matrix::run("looks", &ob_testkit::matrix::STANDARD, &super::matrix::INPUTS, |size, input| {
        if super::matrix::too_small(size) {
            return vec![];
        }
        drawn += 1;
        let sc = super::matrix::scale_of(size);
        let (lw, lh) = (size.w as f32 / sc, size.h as f32 / sc);
        let ctx = egui::Context::default();
        crate::editor::theme::apply(&ctx);
        let mut p = Page::new();
        p.query = "tex".into();
        p.opener = Box::new(Rec::default());
        let inner = egui::Rect::from_min_size(egui::pos2(20.0, 20.0), egui::vec2(lw - 100.0, lh - 150.0));
        let keys = input != ob_look::legends::InputKind::Mouse;
        for _ in 0..3 {
            let mut out = ctx.run_ui(raw_input((size.w, size.h), sc, 1, vec![]), |ui| {
                p.draw(ui, inner, keys, true, Some(src(&w, &d, &e, Some(&text))));
            });
            out.textures_delta.clear();
        }
        let dr = &p.last;
        let inside = inner.expand(1.0);
        let mut bad = vec![];
        for r in dr.rows.iter().chain(dr.viewer.iter()).chain(&dr.buttons).chain(dr.search.iter()).chain(dr.strip.iter()).chain(&dr.pictures) {
            if !inside.contains_rect(*r) {
                bad.push(format!("{r:?} outside {inner:?}"));
            }
        }
        if dr.rows.is_empty() || dr.viewer.is_none() || dr.buttons.len() != 3 {
            bad.push("no rows, no viewer or not three buttons".into());
        }
        let v = dr.viewer.unwrap_or(egui::Rect::NOTHING);
        if dr.rows.iter().any(|r| r.intersects(v)) {
            bad.push("a row overlaps the viewer".into());
        }
        if dr.buttons.iter().any(|b| !v.expand(1.0).contains_rect(*b)) {
            bad.push("a button leaves the viewer".into());
        }
        if dr.strip.is_some_and(|s| dr.rows.iter().any(|r| r.intersects(s)) || v.intersects(s)) {
            bad.push("the strip meets a row or the viewer".into());
        }
        bad
    });
    report.finish("looks");
    assert!(drawn >= 12, "{drawn}");
    let _ = std::fs::remove_dir_all(d.parent().unwrap());
}

#[test]
fn the_browsers_open_in_looks_goes_to_looks_for_a_texture_the_mod_does_not_paint() {
    let d = dir("fromb");
    let mut s = Studio::new(d.parent().unwrap().to_path_buf(), Some("m"));
    frames(&mut s, (1280, 800), 1.0, 1);
    s.browser_act(super::browser::Act::OpenTexture { hash: 0x1A2B, name: "ROAD".into() });
    assert_eq!(s.nav.workspace, Workspace::Looks);
    assert_eq!(s.looks.query, "0x00001A2B");
    assert!(s.verdict.is_none(), "no command-line hint: {:?}", s.verdict);
    let _ = std::fs::remove_dir_all(d.parent().unwrap());
}

#[test]
fn a_click_on_a_surface_names_its_texture() {
    use ob_formats::formats::solid::{Material, Solid, Vertex};
    let mut w = region();
    let v = |x: f32, y: f32| Vertex { position: [x, y, 0.0], color: [255; 4], uv: [0.0; 2] };
    w.solids.push(Solid {
        name: "ROAD".into(),
        hash: 1,
        bbox_min: [-50.0, -50.0, 0.0],
        bbox_max: [50.0, 50.0, 0.0],
        textures: vec![11],
        vertices: vec![v(-50.0, -50.0), v(50.0, -50.0), v(50.0, 50.0)],
        normals: vec![],
        light_materials: vec![],
        indices: vec![0, 1, 2],
        materials: vec![Material { texture_slot: 0, light_material: 0xFF, first_index: 0, index_count: 3, flags: 0 }],
        mesh_flags: 0,
        markers: vec![],
        light_markers: vec![],
    });
    w.placements.push(ob_assets::world::Placement {
        solid: w.solids.len() - 1,
        low_solid: None,
        mid_solid: None,
        transform: glam::Mat4::IDENTITY,
        section: 1,
        flags: 0,
        cull_radius: 100.0,
    });
    // A big piece (over the prop pick's size limit) is still picked: down onto the triangle.
    let p = crate::editor::viewport::pick_texture(&w, glam::Vec3::new(20.0, -10.0, 8.0), -glam::Vec3::Z, &|_| false).unwrap();
    assert_eq!((p.hash, p.name.as_str()), (11, "TEX_1"));
    assert!((p.distance - 8.0).abs() < 1e-3);
    // Beside the triangle, or hidden by the view: nothing.
    assert!(crate::editor::viewport::pick_texture(&w, glam::Vec3::new(-20.0, 30.0, 8.0), -glam::Vec3::Z, &|_| false).is_none());
    assert!(crate::editor::viewport::pick_texture(&w, glam::Vec3::new(20.0, -10.0, 8.0), -glam::Vec3::Z, &|_| true).is_none());
}
