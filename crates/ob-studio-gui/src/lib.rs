//! The desktop map editor (`overbright-editor`, docs/modding/map-editor.md), a
//! leaf crate over the lower crates. The editor keeps its module
//! folder (`src/editor/`), and the lower crates' modules it uses are imported
//! here under their own names, so its `crate::…` paths read as before.

pub mod editor;
pub mod studio;

// The lower layers through their own crates (no dependency on the game library:
// scripts/checks/crate_layers.sh refuses it).
use ob_assets::{fog, world};
use ob_render::{render, sky};
use ob_core::{draw, platform};
use ob_formats::formats;
use ob_look as launch;

/// The atomic file write.
mod qol {
    pub mod saves {
        pub use ob_core::platform::fs::write_atomic;
    }
}

/// The map data (ob-map) and the map editor's logic on a world.
mod tools {
    pub mod map {
        pub use ob_menus::tools::map::assets;
        pub use ob_assets::tools::map::edit;
        pub use ob_map::tools::map::format::*;
        pub use ob_map::tools::map::{collision, draw, link, ops, race, share, store};
        pub use ob_map::tools::map::format;
        pub use ob_studio::{history, session};
    }
}

// The game's career data: read only through `tools::map::assets` (the tests
// read it directly to check against the real tracks).
#[cfg(test)]
mod frontend {
    pub mod career {
        pub use ob_menus::frontend::career::CareerData;
        pub use ob_map::frontend::career::*;
    }
}

// The test kit (crates/ob-testkit, docs/developing/testing.md), bound to the
// lower crates (its hooks name the paths `nfsu2::…`, here this crate's own).
#[cfg(test)]
extern crate self as nfsu2;
#[cfg(test)]
use ob_core::{fingerprint, game_fs};
#[cfg(test)]
mod testkit {
    #![allow(dead_code)]
    ob_testkit::bind!();
}
