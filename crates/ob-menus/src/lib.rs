//! Overbright's menus layer (ARCHITECTURE.md "Layers"): the front end built from the game's FEng packages (screens,
//! widgets, the HUD, the career, the options and their tables) and the performance overlay. On every layer below it
//! (ob-core, ob-formats, ob-map, ob-settings, ob-assets, ob-sim, ob-audio, ob-render); the library (`nfsu2`)
//! re-exports both modules at their old paths.

// The lower layers' modules at the paths these files name (`crate::…`).
pub(crate) use ob_core::{build_info, cache, console, draw, fxhash, game_clock, game_fs, game_root, input, region};
#[cfg(test)]
pub(crate) use ob_core::unique_tag;
pub(crate) use ob_core::fingerprint;
#[cfg(test)]
pub(crate) use ob_core::frame_clock;
pub(crate) use ob_core::platform;

/// Timings (`ob_core::prof`) and the GPU's (crates/ob-render).
pub(crate) mod prof {
    pub use ob_core::prof::*;
    pub use ob_render::prof::gpu;
}
pub(crate) use ob_formats::{exe_tables, formats};
pub(crate) use ob_settings::extras;
pub(crate) use ob_assets::{car, handling, hd_ui_pack, hud_layout, mod_packs, obpack, performance, race, tuning, upscale, upscale_pack};
#[cfg(test)]
pub(crate) use ob_assets::{movie, world};
pub(crate) use ob_sim::{ai, drift, dyno, latency, mark_spot, opponents, outrun, pad, standings};
pub(crate) use ob_audio::audio;

/// The game's data (`ob_assets::game_assets`); the tests that name the menus are here.
pub(crate) mod game_assets {
    pub use ob_assets::game_assets::*;
    #[cfg(test)]
    mod tests;
}
/// Quality-of-life options (`ob_assets::qol`, with the settings store `ob_settings::qol` under it); the tests that
/// need the menus are here.
pub(crate) mod qol {
    pub use ob_assets::qol::*;
    #[cfg(test)]
    mod tests;
    #[cfg(test)]
    mod test_kit;
    #[cfg(test)]
    pub(crate) use test_kit::test_globals;
}
// The render layer's tests that name the menus' option table.
#[cfg(test)]
mod render_tests;
pub(crate) use ob_render::render;

/// This crate's build id (build_support/build_id.rs): the caches its code makes are named and checked by it.
pub const BUILD_ID: ob_core::cache::BuildId = ob_core::cache::BuildId::from_hex(env!("OB_BUILD_ID"));

// The test kit (crates/ob-testkit, docs/developing/testing.md) for this crate's unit tests, bound to this crate
// under the name the kit expects.
#[cfg(test)]
extern crate self as nfsu2;
#[cfg(test)]
mod testkit {
    ob_testkit::bind!();
}

pub mod frontend;
pub mod overlay;
/// The game and the launcher's contract (`game --probe`, `--prepare`, the `error.kind=` line); the library adds `theme`.
pub mod launch;
/// Diagnostics (`ob_core::diag`) and the support file the game and the launcher write.
pub mod diag {
    pub use ob_core::diag::*;
    pub mod support;
}
// The map and texture editor's glue (`tools`), the overlay drawn over the frame, and what the map editor and Studio read of the career data.
pub mod tools;
