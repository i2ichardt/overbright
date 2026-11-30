//! The mod packs' engine table overrides in the game (docs/modding/asset-format/engine-tables.md): at each mount the
//! packs' `tables/*.toml` are read in load order and the tables they make are put in use
//! (`ob_formats::exe_tables::install`). No pack with a table file: the built-in tables, untouched.

use std::path::PathBuf;
use std::sync::Mutex;

use ob_asset_format::engine_tables as et;

/// The files last put in use (a mount with the same files keeps the tables already in use).
static LAST: Mutex<Vec<(String, et::File)>> = Mutex::new(Vec::new());

/// Reads the packs' override files (weakest first) and puts the tables they make in use; a refused file is left out
/// with a log line.
pub fn mount(roots: &[(String, PathBuf)]) {
    let (files, refused) = et::load(roots);
    for r in refused {
        log::warn!("engine table override left out: {r}");
    }
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if *last == files {
        return;
    }
    if !files.is_empty() {
        let names: Vec<String> = files.iter().map(|(p, f)| format!("{p}:{}", f.table)).collect();
        log::info!("engine tables from mod packs (weakest first): {}", names.join(", "));
    }
    ob_formats::exe_tables::install(et::merged(&files));
    *last = files;
}
