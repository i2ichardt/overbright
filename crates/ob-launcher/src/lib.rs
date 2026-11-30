//! Overbright's launcher (docs/launcher.md, ARCHITECTURE.md "Layers"): the window that finds and checks the game folder,
//! keeps the settings, runs the Mods and Saves pages and starts the game, and the `overbright` program that runs it
//! (src/bin/overbright.rs). On the layers below it (ob-core, ob-formats, ob-asset-format, ob-map, ob-settings, ob-assets,
//! ob-menus, ob-render); the library (`nfsu2`) re-exports the module at its old path.

// The lower layers' modules at the paths these files name (`crate::…`).
pub(crate) use ob_core::{build_info, cache, console, fingerprint, game_fs};
#[cfg(test)]
pub(crate) use ob_core::unique_tag;
#[cfg(test)]
pub(crate) use ob_assets::upscale;
pub(crate) use ob_formats::formats;
pub(crate) use ob_assets::{car, game_assets, hd_ui_pack, hud_mod, mod_packs, movie, obpack, qol, texture_mods, tpf_import};
pub(crate) use ob_menus::{frontend, launch};
pub(crate) use ob_look::theme;

/// Diagnostics (`ob_core::diag`) and the support file (the menus layer's).
pub(crate) mod diag {
    pub use ob_core::diag::*;
    pub use ob_menus::diag::support;
}

/// Operating-system specifics (`ob_core::platform`) and the render crate's: the window icon and the monitors' modes.
pub(crate) mod platform {
    pub use ob_core::platform::*;
    pub use ob_render::platform::{icon, monitor};
}

/// The map tools (`ob_assets::tools`, which carries the map data's modules).
pub(crate) use ob_assets::tools;

/// The display facts the launcher's graphics page names (`ob_render::render::display`).
pub(crate) mod render {
    pub use ob_render::render::display;
    pub use ob_render::render::enh;
}

/// This crate's build id (build_support/build_id.rs): what the About line shows.
pub const BUILD_ID: ob_core::cache::BuildId = ob_core::cache::BuildId::from_hex(env!("OB_BUILD_ID"));

// The test kit (crates/ob-testkit, docs/developing/testing.md) for this crate's unit tests, bound to this crate under the
// name the kit expects.
#[cfg(test)]
extern crate self as nfsu2;
#[cfg(test)]
mod testkit {
    ob_testkit::bind!();
}

/// The launcher (`overbright`, docs/launcher.md).
pub mod launcher;
