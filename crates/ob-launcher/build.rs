//! The launcher's build script: its build id (build_support/build_id.rs: its sources and the ids of the crates below it),
//! the version stamp (`OB_VERSION`, `OB_COMMIT`, `OB_SOURCE_URL`), the test kit's switches (`ob_game`, `ob_private`) and, for
//! Windows targets, `overbright.exe`'s icon, version resource and manifest (build_support/windows_res.rs, shared with the
//! root package).

#[path = "../../build_support/build_id.rs"]
mod build_id;
#[path = "../../build_support/icon_art.rs"]
mod icon_art;
#[path = "../../build_support/stamp.rs"]
mod stamp;
#[path = "../../build_support/windows_res.rs"]
mod windows_res;

fn main() {
    build_id::emit("../../Cargo.lock");
    let here = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    stamp::test_cfgs(&here.join("../.."));
    let (version, commit) = stamp::version_stamp();
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
        windows_res::build(&out, &version, &commit, &["overbright"]);
    }
}
