//! What to paste into an agent's client to connect it to the open mod: the command that starts the MCP server and
//! the same as the JSON an agent client's list of MCP servers takes. The window's Agents page shows both; they are
//! built here so the words the page shows are the words `overbright-studio-cli mcp` takes.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::Mode;

/// The server's name in a client's list.
pub const NAME: &str = "overbright-studio";

/// One way to connect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Connection {
    /// The command-line tool's file.
    pub program: PathBuf,
    /// The open mod's folder.
    pub mod_dir: PathBuf,
    pub mode: Mode,
}

/// The command-line tool next to the running program (the window's own folder), else its bare name for the
/// system's search path.
pub fn program_near(current_exe: Option<&Path>) -> PathBuf {
    let name = if cfg!(windows) { format!("{}.exe", crate::cli::PROGRAM) } else { crate::cli::PROGRAM.to_string() };
    current_exe
        .and_then(Path::parent)
        .map(|d| d.join(&name))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from(name))
}

/// `text` as one word of a shell's command line.
pub fn quote(text: &str) -> String {
    let plain = !text.is_empty() && text.chars().all(|c| c.is_ascii_alphanumeric() || "/._-:=,+@\\".contains(c));
    if plain || (cfg!(windows) && !text.contains('"') && !text.contains(' ')) {
        text.to_string()
    } else if cfg!(windows) {
        format!("\"{text}\"")
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}

impl Connection {
    /// The arguments after the program: `mcp --mod DIR` and the mode's flag (none for read-only).
    pub fn args(&self) -> Vec<String> {
        let mut a = vec!["mcp".to_string(), "--mod".to_string(), self.mod_dir.display().to_string()];
        match self.mode {
            Mode::ReadOnly => {}
            Mode::Suggest => a.push("--suggest".into()),
            Mode::Write => a.push("--write".into()),
        }
        a
    }

    /// The command to paste into an agent client that takes one.
    pub fn command(&self) -> String {
        let mut words = vec![quote(&self.program.display().to_string())];
        words.extend(self.args().iter().map(|a| quote(a)));
        words.join(" ")
    }

    /// The entry for a client's JSON list of MCP servers (`mcpServers`).
    pub fn config(&self) -> String {
        let v = json!({ "mcpServers": { NAME: { "command": self.program.display().to_string(), "args": self.args() } } });
        serde_json::to_string_pretty(&v).unwrap_or_default()
    }
}
