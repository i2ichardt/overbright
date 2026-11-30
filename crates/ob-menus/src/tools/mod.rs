//! The opt-in modding tools (docs/modding/texture-editor.md, docs/modding/map-editor.md):
//! off by default and unreachable until the game is started with
//! `--editor`, then opened with their hotkey.
//! Native play never reaches this code.

/// Map mods' world side (crates/ob-assets) and the map data (crates/ob-map) under it; here the adapter over the
/// career data and the tests.
pub mod map {
    pub use ob_assets::tools::map::*;
    pub mod assets;
    #[cfg(test)]
    mod tests;
}
pub mod overlay;
pub mod texed;
