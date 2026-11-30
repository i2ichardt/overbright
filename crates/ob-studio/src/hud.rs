//! A mod's HUD layout as a document of its history (`frontend/ui/hud-layout.toml`, docs/modding/hud-layout.md): the
//! edits Studio's HUD view and the command line make, each one step of the history. The file is the pack format's own,
//! so a mod exported as a pack carries it.

use std::collections::BTreeMap;

use ob_assets::hud_layout::{self, HudLayout, MAX_OFFSET, SCALE_RANGE};

use crate::history::{History, Outcome};

/// Where the mod keeps it.
pub const FILE: &str = hud_layout::FILE;

/// The layout a history holds: empty without the file; the reason when the file does not read.
pub fn read(text: Option<&str>) -> Result<HudLayout, String> {
    match text {
        None => Ok(HudLayout::default()),
        Some(t) => hud_layout::parse(t).map(|(l, _)| l),
    }
}

/// One change of one object's entry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edit {
    Dx(f32),
    Dy(f32),
    Scale(f32),
    Hidden(bool),
    /// None: the native rule again.
    Anchor(Option<(i8, i8)>),
    /// Back to the native values: the entry goes.
    Reset,
}

impl Edit {
    /// The step's name in the history.
    pub fn label(self) -> String {
        match self {
            Edit::Dx(_) | Edit::Dy(_) => "Move a HUD element".into(),
            Edit::Scale(_) => "Resize a HUD element".into(),
            Edit::Hidden(true) => "Hide a HUD element".into(),
            Edit::Hidden(false) => "Show a HUD element".into(),
            Edit::Anchor(_) => "Anchor a HUD element".into(),
            Edit::Reset => "Reset a HUD element".into(),
        }
    }
}

/// `e` on the entry of `guid` in `package`, kept within the file's ranges; false when nothing changed.
pub fn apply(l: &mut HudLayout, package: &str, guid: u32, e: Edit) -> bool {
    let before = l.objects.get(package).and_then(|m| m.get(&guid)).copied();
    let mut a = before.unwrap_or_default();
    match e {
        Edit::Dx(v) => a.dx = v.clamp(-MAX_OFFSET, MAX_OFFSET),
        Edit::Dy(v) => a.dy = v.clamp(-MAX_OFFSET, MAX_OFFSET),
        Edit::Scale(v) => a.scale = v.clamp(SCALE_RANGE.0, SCALE_RANGE.1),
        Edit::Hidden(h) => a.hidden = h,
        Edit::Anchor(w) => a.anchor = w,
        Edit::Reset => {
            let gone = l.objects.get_mut(package).is_some_and(|m| m.remove(&guid).is_some());
            if l.objects.get(package).is_some_and(BTreeMap::is_empty) {
                l.objects.remove(package);
            }
            return gone;
        }
    }
    if before.is_none() && a.is_identity() {
        return false;
    }
    if before == Some(a) {
        return false;
    }
    l.objects.entry(package.to_string()).or_default().insert(guid, a);
    true
}

/// The layout as one step of the mod's history, saved. False when it changed nothing.
pub fn commit(h: &mut History, author: &str, label: &str, l: &HudLayout) -> anyhow::Result<bool> {
    let text = if l.is_empty() { None } else { Some(l.write()) };
    let docs = BTreeMap::from([(FILE.to_string(), text)]);
    match h.commit(author, label, docs)? {
        Outcome::Made(_) => {}
        Outcome::Unchanged => return Ok(false),
        other => anyhow::bail!("not changed: {other:?}"),
    }
    h.save()?;
    Ok(true)
}

/// Starts the mod's layout from the native HUD (every object, nothing changed), as one step. False when the mod has a
/// layout already (it is never written over).
pub fn start_from_native(h: &mut History, author: &str, native_text: &str) -> anyhow::Result<bool> {
    if h.doc(FILE).is_some() {
        return Ok(false);
    }
    let docs = BTreeMap::from([(FILE.to_string(), Some(native_text.to_string()))]);
    match h.commit(author, "Start the HUD from the native layout", docs)? {
        Outcome::Made(_) => {}
        Outcome::Unchanged => return Ok(false),
        other => anyhow::bail!("not changed: {other:?}"),
    }
    h.save()?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_stay_in_range_and_reset_takes_the_entry_away() {
        let mut l = HudLayout::default();
        assert!(!apply(&mut l, "P", 1, Edit::Scale(1.0)), "native values are no entry");
        assert!(apply(&mut l, "P", 1, Edit::Dx(1e9)));
        assert_eq!(l.of("P").unwrap()[&1].dx, MAX_OFFSET);
        assert!(apply(&mut l, "P", 1, Edit::Scale(0.0)));
        assert_eq!(l.of("P").unwrap()[&1].scale, SCALE_RANGE.0);
        assert!(apply(&mut l, "P", 1, Edit::Anchor(Some((1, 1)))));
        assert!(!apply(&mut l, "P", 1, Edit::Anchor(Some((1, 1)))));
        assert!(apply(&mut l, "P", 1, Edit::Reset));
        assert!(l.is_empty());
        assert!(!apply(&mut l, "P", 1, Edit::Reset));
    }

    #[test]
    fn a_layout_the_view_writes_reads_back() {
        let mut l = HudLayout::default();
        apply(&mut l, "HUD_Drag", 0xAB, Edit::Hidden(true));
        apply(&mut l, "HUD_Drag", 0xAB, Edit::Anchor(Some((-1, 0))));
        assert_eq!(read(Some(&l.write())).unwrap(), l);
        assert!(read(Some("schema = [")).is_err());
        assert!(read(None).unwrap().is_empty());
    }
}
