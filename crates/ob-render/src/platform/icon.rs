//! The windows' icon (game, launcher, map editor): the same drawing as the
//! exes' icon resource and the Linux `overbright.png` (build_support/icon_art.rs,
//! compiled into all of them): the launcher's lime ring on a dark tile. Windows shows
//! it in the title bar, the taskbar and Alt+Tab; X11 window managers show
//! it too (`_NET_WM_ICON`); Wayland takes no icon from the client.

pub mod art {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../build_support/icon_art.rs"));
}

/// The icon's size in the window: 64×64 (Windows scales it to the small
/// and big icon sizes; the exe resource carries 16 to 256).
pub const SIZE: u32 = 64;

/// Straight RGBA, `n`×`n`, rows top to bottom.
pub fn rgba(n: u32) -> Vec<u8> {
    art::draw(n).into_iter().flatten().collect()
}

/// The window icon for winit (None only if winit refuses the buffer).
pub fn window_icon() -> Option<winit::window::Icon> {
    winit::window::Icon::from_rgba(rgba(SIZE), SIZE, SIZE).ok()
}
