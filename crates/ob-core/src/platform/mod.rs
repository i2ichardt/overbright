//! Operating-system specifics shared by the game and the tools: where
//! Overbright keeps its files ([`dirs`]), path forms ([`paths`]), the window
//! icon (`icon`) and a monitor's modes read safely (`monitor`; both in the
//! library, `nfsu2::platform`, as they use winit), the timer
//! resolution ([`timer`]), the player's line when no Vulkan driver is found
//! ([`vulkan`]) and the Windows-only calls behind them (`win`, `cfg(windows)`).
//! docs/playing/platform-dirs.md.

pub mod dirs;
pub mod fs;
pub mod guard;
pub mod paths;
pub mod timer;
pub mod vulkan;
#[cfg(windows)]
pub mod win;

/// The original's CD path (SPEED2.EXE 0x5B7A80, traced): the game disc's
/// drive when a CD-ROM drive holds `bin.dat` ([`win::game_disc`],
/// 0x5BF460), else the registry's `CD Drive` ([`win::registry_cd_drives`]),
/// with where it came from. The streamed-audio archive is looked for there
/// when the install folder has none (0x458890). None off Windows.
pub fn cd_path() -> Option<(std::path::PathBuf, String)> {
    #[cfg(windows)]
    {
        if let Some(d) = win::game_disc() {
            let w = format!("the game disc in {}", d.display());
            return Some((d, w));
        }
        win::registry_cd_drives().into_iter().next().map(|d| {
            let w = format!("the registry's CD Drive ({})", d.display());
            (d, w)
        })
    }
    #[cfg(not(windows))]
    None
}
