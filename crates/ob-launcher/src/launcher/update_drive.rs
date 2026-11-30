//! The updater's steps as command-line steps, for the Windows smoke (`scripts/checks/wine_smoke.sh`, case `l_update`):
//! `overbright --update-test <step>`. Built only with the `dev-harness` feature; the shipping launcher has none of it.
//! Each step runs the launcher's own code ([`update_check`](super::update_check) and
//! [`update_swap`](super::update_swap)) from the folder of the running program and prints one `key: value` line per
//! fact. The release list comes from `OVERBRIGHT_UPDATE_TEST_URL` (a loopback address only, see `update_check`).

use super::update_check::{Found, UreqHttp, check, protected};
use super::update_swap::{Plan, finish_remove_new, finish_remove_old, note_started, plan, roll_back};

/// Runs one step; the error is the line to print.
pub fn run(step: &str, arg: Option<&str>) -> Result<(), String> {
    let own = std::env::current_exe().map_err(|e| e.to_string())?.parent().ok_or("no folder")?.to_path_buf();
    match step {
        // The check as the window makes it, against a version older than any release.
        "find" => match check(&UreqHttp, "0.0.1")? {
            Found::Newer(r) => println!("found: {}", r.version),
            Found::UpToDate => println!("found: none"),
        },
        // Check, download, verify, unpack beside this folder.
        "install" => {
            let Found::Newer(r) = check(&UreqHttp, "0.0.1")? else { return Err("no newer release".into()) };
            let s = super::update_swap::stage(&UreqHttp, &r, &own)?;
            println!("staged: {} {}", s.dir.display(), s.version);
        }
        // The new version has started a game.
        "started" => {
            note_started(&own);
            println!("noted");
        }
        // What the next start of this folder does about a swap, then does it (the removals run here, not on a worker).
        "housekeeping" => match plan(&own, false) {
            Plan::Nothing => println!("plan: nothing"),
            Plan::Forget => println!("plan: forget"),
            Plan::OfferRollback { .. } => println!("plan: offer-rollback"),
            Plan::RemoveOld { .. } => match finish_remove_old(&own, &protected()) {
                Ok(()) => println!("plan: remove-old\nresult: removed"),
                Err(e) => println!("plan: remove-old\nresult: stays ({e})"),
            },
            Plan::RemoveNew { .. } => match finish_remove_new(&own, &protected()) {
                Ok(()) => println!("plan: remove-new\nresult: removed"),
                Err(e) => println!("plan: remove-new\nresult: stays ({e})"),
            },
        },
        // "Go back to <old version>" from the new folder.
        "rollback" => println!("rollback: {}", roll_back(&own)?.display()),
        // A running program: waits until the file named by `arg` exists (at most two minutes).
        "hold" => {
            let file = arg.ok_or("hold <file>")?;
            println!("holding");
            for _ in 0..1200 {
                if std::path::Path::new(file).exists() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
        _ => return Err(format!("--update-test: unknown step {step}")),
    }
    Ok(())
}
