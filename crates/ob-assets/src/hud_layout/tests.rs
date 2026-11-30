use super::*;

fn ok(text: &str) -> (HudLayout, Vec<(String, String)>) {
    parse(text).expect("a layout")
}

#[test]
fn a_layout_reads_offsets_scales_and_hides() {
    let (l, bad) = ok(r#"
schema = "ob.hud-layout/1.0"
[object."HUD_SingleRace/0x0000AB12"]
dx = 12
dy = -8.5
scale = 1.25
[object."HUD_Drag/0xDEADBEEF"]
hidden = true
"#);
    assert!(bad.is_empty());
    let a = l.of("HUD_SingleRace").unwrap()[&0xAB12];
    assert_eq!((a.dx, a.dy, a.scale, a.hidden), (12.0, -8.5, 1.25, false));
    assert!(l.of("HUD_Drag").unwrap()[&0xDEAD_BEEF].hidden);
}

#[test]
fn a_wrong_entry_is_left_out_and_named() {
    let (l, bad) = ok(r#"
schema = "ob.hud-layout/1.0"
[object."HUD_SingleRace/0x1"]
dx = 1e9
[object."HUD_SingleRace/0x2"]
scale = 0
[object."HUD_SingleRace/0x3"]
colour = "red"
[object."nonsense"]
dx = 1
[object."HUD_SingleRace/0x4"]
dx = 3
"#);
    let keys: Vec<&str> = bad.iter().map(|b| b.0.as_str()).collect();
    assert_eq!(keys.len(), 4, "{bad:?}");
    assert_eq!(l.of("HUD_SingleRace").unwrap().len(), 1);
    assert_eq!(l.of("HUD_SingleRace").unwrap()[&4].dx, 3.0);
}

#[test]
fn a_file_that_is_no_layout_is_refused() {
    assert!(parse("not toml [").unwrap_err().contains("TOML"));
    assert!(parse("[object]").unwrap_err().contains("schema"));
    assert!(parse("schema = \"ob.hud-layout/2.0\"").unwrap_err().contains("2.0"));
}

#[test]
fn the_stronger_pack_replaces_the_whole_entry() {
    let (mut a, _) = ok("schema = \"ob.hud-layout/1.0\"\n[object.\"P/0x1\"]\ndx = 1\ndy = 2\n");
    let (b, _) = ok("schema = \"ob.hud-layout/1.0\"\n[object.\"P/0x1\"]\ndx = 5\n[object.\"P/0x2\"]\nhidden = true\n");
    a.over(b);
    let p = a.of("P").unwrap();
    assert_eq!((p[&1].dx, p[&1].dy), (5.0, 0.0));
    assert!(p[&2].hidden);
}

#[test]
fn a_missing_or_bad_file_gives_no_layout() {
    let dir = std::env::temp_dir().join(format!("hud-layout-{}", ob_core::unique_tag()));
    std::fs::create_dir_all(dir.join("frontend/ui")).unwrap();
    assert!(read_pack("none", &dir).is_none());
    std::fs::write(dir.join(FILE), "schema = [").unwrap();
    assert!(read_pack("bad", &dir).is_none());
    std::fs::write(dir.join(FILE), "schema = \"ob.hud-layout/1.0\"\n[object.\"P/0x1\"]\ndx = 2\n").unwrap();
    assert_eq!(read_pack("good", &dir).unwrap().of("P").unwrap()[&1].dx, 2.0);
    let _ = std::fs::remove_dir_all(&dir);
}
