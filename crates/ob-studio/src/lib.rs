//! Overbright Studio's operation layer, without a window (ARCHITECTURE.md, "Studio"): what Studio's window
//! (crates/ob-studio-gui), its command-line tool and its MCP adapter share.
//!
//! It does not depend on the game library (`nfsu2`): it reads the game through the lower crates (ob-assets,
//! ob-audio, ob-menus) and talks to a running test game through the programs, not a library link
//! (`scripts/checks/crate_layers.sh` refuses the dependency).

pub mod automation;
pub mod browse;
pub mod browser;
pub mod changes;
pub mod chase_view;
pub mod cli;
pub mod collision_view;
pub mod create;
pub mod data;
pub mod extensions;
pub mod dyno;
pub mod history;
pub mod keys;
pub mod looks;
pub mod mcp;
pub mod hud;
pub mod merge;
pub mod placement_checks;
pub mod player;
pub mod records;
pub mod registry;
pub mod runs;
pub mod session;
pub mod share;
pub mod validate;
pub mod vcs;
pub mod vcs_merge;
pub mod world_checks;
pub mod writer_bugs;

/// The documents of a mod's history: the map (`map.obmap`), the texture list (`looks.toml`, [`looks`]), the HUD
/// layout (`frontend/ui/hud-layout.toml`, [`hud`]) and the record overlays of the cars, the performance packages and
/// the preset rides (`records/car.toml`, `part.toml`, `preset.toml`, [`records`]).
pub const MOD_DOCS: &[&str] =
    &[ob_map::tools::map::store::FILE, looks::FILE, hud::FILE, records::FILES[0], records::FILES[1], records::FILES[2]];
