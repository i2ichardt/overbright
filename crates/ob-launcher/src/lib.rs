//! Overbright's launcher (docs/launcher.md, ARCHITECTURE.md "Layers"): the window that finds and checks the game folder,
//! keeps the settings, runs the Mods and Saves pages and starts the game, and the `overbright` program that runs it
//! (src/bin/overbright.rs). On the layers below it (ob-core, ob-formats, ob-asset-format, ob-map, ob-settings, ob-assets,
//! ob-menus, ob-render).

/// This crate's build id (build_support/build_id.rs): what the About line shows.
pub const BUILD_ID: ob_core::cache::BuildId = ob_core::cache::BuildId::from_hex(env!("OB_BUILD_ID"));

// The test kit (crates/ob-testkit, docs/developing/testing.md) for this crate's unit tests, bound to this crate.
#[cfg(test)]
mod testkit {
    ob_testkit::bind!();
}

/// The launcher (`overbright`, docs/launcher.md).
pub mod launcher;
