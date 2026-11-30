//! The agents commands (docs/modding/studio-cli.md, "MCP server"): what the Agents page shows and does. `agents
//! show` reads the journal, the suggestions and the control file of the mod's editor folder; `agents stop`,
//! `agents resume` and `agents mode` write the control file the MCP server reads before every call; `suggestions
//! accept` and `suggestions reject` decide a suggestion. The deciding commands are the user's: they are not tools.

use std::path::Path;

use serde_json::{Value, json};

use super::{Done, Env, FAILED, OK, USAGE, args, fail};
use crate::mcp::session::{self, Control};
use crate::mcp::{Mode, suggest};

pub(super) fn run(name: &str, line: &args::Line, env: &Env, dir: &Path) -> Done {
    let edir = dir.join(ob_map::tools::map::store::EDITOR_DIR);
    let id = || line.args.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
    match name {
        "agents.show" => show(&edir),
        "agents.stop" | "agents.resume" => {
            let stop = name == "agents.stop";
            let mut c = session::read_control(&edir);
            c.stopped = stop;
            set(&edir, c, if stop { "Agents are stopped: every tool call is refused" } else { "Agents may work again" })
        }
        "agents.mode" => {
            let word = line.args.get("mode").and_then(Value::as_str).unwrap_or_default();
            let Some(mode) = Mode::from_word(word) else {
                return fail(USAGE, format!("--mode: expected read-only, suggest or write, got `{word}`"));
            };
            let mut c = session::read_control(&edir);
            c.mode = Some(mode.word().into());
            set(&edir, c, &format!("Agents may at most: {}", mode.word()))
        }
        "suggestions.reject" => match suggest::reject(&edir, &id()) {
            Ok(s) => Done {
                code: OK,
                doc: json!({ "suggestion": s.id, "status": s.status }),
                text: vec![format!("Rejected: {}", s.label)],
            },
            Err(e) => fail(FAILED, e),
        },
        _ => match suggest::accept(env, dir, &id()) {
            Ok((s, doc)) if s.status == "accepted" => {
                let step = s.step.map(|n| n.to_string()).unwrap_or_default();
                Done {
                    code: OK,
                    doc: json!({ "suggestion": s.id, "status": s.status, "step": s.step, "outcome": doc["outcome"] }),
                    text: vec![format!("Made step {step}: {}", s.label)],
                }
            }
            Ok((s, _)) => {
                let mut d = fail(FAILED, format!("refused: {}", s.why));
                d.doc["suggestion"] = json!(s.id);
                d.doc["status"] = json!(s.status);
                d
            }
            Err(e) => fail(FAILED, e),
        },
    }
}

fn set(edir: &Path, c: Control, said: &str) -> Done {
    match session::write_control(edir, &c) {
        Ok(()) => Done {
            code: OK,
            doc: json!({ "control": { "stopped": c.stopped, "mode": c.mode } }),
            text: vec![said.to_string()],
        },
        Err(e) => fail(FAILED, e),
    }
}

fn show(edir: &Path) -> Done {
    let all = session::read(edir);
    let latest = session::latest(&all);
    let control = session::read_control(edir);
    let suggestions = suggest::list(edir);
    let mut text = Vec::new();
    match &latest.session {
        Some(s) => text.push(format!("Agent {} connected ({}){}", s.agent, s.mode, if latest.earlier > 0 { format!(", {} earlier connection(s)", latest.earlier) } else { String::new() })),
        None => text.push("No agent has connected to this mod".into()),
    }
    for e in &latest.lines {
        let step = e.step.map(|n| format!(" -> step {n}")).unwrap_or_default();
        text.push(format!("  {} {}: {}{step}", e.kind, if e.tool.is_empty() { &e.outcome } else { &e.tool }, e.result));
    }
    for s in suggestions.iter().filter(|s| s.pending()) {
        text.push(format!("  suggestion {}: {} ({})", s.id, s.label, s.status));
    }
    if control.stopped {
        text.push("Agents are stopped".into());
    }
    let doc = json!({
        "session": latest.session,
        "earlier_sessions": latest.earlier,
        "calls": latest.lines,
        "suggestions": suggestions,
        "control": { "stopped": control.stopped, "mode": control.mode },
    });
    Done { code: OK, doc, text }
}
