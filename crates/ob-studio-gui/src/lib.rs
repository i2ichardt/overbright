//! The desktop map editor (`overbright-editor`, docs/modding/map-editor.md), a
//! leaf crate over the lower crates (no dependency on the game library:
//! scripts/checks/crate_layers.sh refuses it).

pub mod clip;
pub mod editor;
pub mod studio;

// The test kit (crates/ob-testkit, docs/developing/testing.md), bound to the
// lower crates.
#[cfg(test)]
mod testkit {
    #![allow(dead_code)]
    ob_testkit::bind!();
}
