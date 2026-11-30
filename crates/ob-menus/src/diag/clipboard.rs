//! The system clipboard through the system's own tools, never through a linked library: copying runs Windows `clip`,
//! macOS `pbcopy`, Wayland `wl-copy` or X11 `xclip` / `xsel`; pasting runs PowerShell's `Get-Clipboard`, `pbpaste`,
//! `wl-paste` or `xclip -o` / `xsel -o`. The launcher's "Copy for a bug report" and the text fields of Studio and the
//! map editor use the same two functions. A clipboard library would bring its platform crates into the release's
//! licence list (docs/developing/building-releases.md); the tools are the system's own and add nothing to ship.

use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long a paste tool may take before the paste is given up (a hung selection owner must not freeze a window).
const PASTE_LIMIT: Duration = Duration::from_millis(800);

/// Puts `text` on the clipboard. Err with the words when no tool could be used.
pub fn copy_text(text: &str) -> Result<(), String> {
    let tools: Vec<(&str, &[&str])> = if cfg!(windows) {
        vec![("clip", &[][..])]
    } else if cfg!(target_os = "macos") {
        vec![("pbcopy", &[][..])]
    } else {
        vec![
            ("wl-copy", &[][..]),
            ("xclip", &["-selection", "clipboard"][..]),
            ("xsel", &["--clipboard", "--input"][..]),
        ]
    };
    let bytes: Vec<u8> = if cfg!(windows) {
        // clip.exe reads UTF-16 with a byte order mark as it is.
        std::iter::once(0xFEFFu16).chain(text.encode_utf16()).flat_map(u16::to_le_bytes).collect()
    } else {
        text.as_bytes().to_vec()
    };
    for (tool, args) in tools {
        let mut cmd = Command::new(tool);
        cmd.args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
        no_window(&mut cmd);
        let Ok(mut child) = cmd.spawn() else { continue };
        let wrote = child.stdin.take().is_some_and(|mut i| i.write_all(&bytes).is_ok());
        let t0 = Instant::now();
        // xclip and wl-copy stay behind to serve the clipboard: a tool that is still running after a moment has
        // taken the text.
        let ok = loop {
            match child.try_wait() {
                Ok(Some(st)) => break wrote && st.success(),
                Ok(None) if t0.elapsed() < Duration::from_millis(1500) => std::thread::sleep(Duration::from_millis(20)),
                Ok(None) => break wrote,
                Err(_) => break false,
            }
        };
        if ok {
            return Ok(());
        }
    }
    Err("no clipboard tool answered".into())
}

/// The clipboard's text, or None when there is none or no tool could be used (the caller then keeps what it has).
pub fn paste_text() -> Option<String> {
    // Windows: the clipboard itself (no PowerShell start-up, no tool that can be missing).
    #[cfg(windows)]
    if let Some(t) = win32_paste() {
        return Some(t);
    }
    let tools: Vec<(&str, Vec<&str>)> = if cfg!(windows) {
        vec![("powershell", vec!["-NoProfile", "-NonInteractive", "-Command", "Get-Clipboard -Raw"])]
    } else if cfg!(target_os = "macos") {
        vec![("pbpaste", vec![])]
    } else {
        vec![
            ("wl-paste", vec!["--no-newline"]),
            ("xclip", vec!["-selection", "clipboard", "-o"]),
            ("xsel", vec!["--clipboard", "--output"]),
        ]
    };
    for (tool, args) in tools {
        let mut cmd = Command::new(tool);
        cmd.args(&args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
        no_window(&mut cmd);
        let Ok(mut child) = cmd.spawn() else { continue };
        let Some(mut out) = child.stdout.take() else { continue };
        // Read on a thread so a tool that hangs cannot hold the window.
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = out.read_to_end(&mut b);
            let _ = tx.send(b);
        });
        match rx.recv_timeout(PASTE_LIMIT) {
            Ok(b) => {
                let ok = child.wait().is_ok_and(|s| s.success());
                if ok && let Ok(t) = String::from_utf8(b) {
                    let t = if cfg!(windows) { t.trim_end_matches(['\r', '\n']).to_string() } else { t };
                    if !t.is_empty() {
                        return Some(t);
                    }
                }
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
    None
}

/// No console window flashes up for a tool on Windows.
fn no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

/// The clipboard's Unicode text through the Win32 clipboard functions, declared by hand against their documented
/// signatures (no binding crate; the same way as `ob_core::platform::win`). `clip` only copies, so a paste needs
/// this.
#[cfg(windows)]
fn win32_paste() -> Option<String> {
    use std::ffi::c_void;
    const CF_UNICODETEXT: u32 = 13;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(owner: *mut c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(format: u32) -> *mut c_void;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalLock(mem: *mut c_void) -> *mut c_void;
        fn GlobalUnlock(mem: *mut c_void) -> i32;
        fn GlobalSize(mem: *mut c_void) -> usize;
    }
    // SAFETY: the clipboard is opened for the reads and closed again on every path; the locked block is read only
    // up to its own size (a text without its terminating zero is not read past the end).
    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }
        let h = GetClipboardData(CF_UNICODETEXT);
        let mut out = None;
        if !h.is_null() {
            let p = GlobalLock(h) as *const u16;
            if !p.is_null() {
                let max = GlobalSize(h) / 2;
                let mut n = 0;
                while n < max && *p.add(n) != 0 {
                    n += 1;
                }
                out = Some(String::from_utf16_lossy(std::slice::from_raw_parts(p, n)).replace("\r\n", "\n"));
                GlobalUnlock(h);
            }
        }
        CloseClipboard();
        out.filter(|t| !t.is_empty())
    }
}

#[cfg(all(test, windows))]
mod tests {
    /// What `clip` copies, the clipboard functions paste (also under Wine).
    #[test]
    fn a_copy_by_clip_is_pasted_by_the_clipboard_functions() {
        if super::copy_text("Overbright ü clipboard").is_ok() {
            std::thread::sleep(std::time::Duration::from_millis(300));
            assert_eq!(super::paste_text().as_deref(), Some("Overbright ü clipboard"));
        }
    }
}
